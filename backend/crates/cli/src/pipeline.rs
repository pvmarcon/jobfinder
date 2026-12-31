use anyhow::Result;
use chrono::Utc;
use connectors::{FetchOptions, SourceSpec, SourcesRegistry, build_http_client, fetch_source};
use domain::{
    ChannelStatus, JobCard, RawJob, UserActionState, canonicalize_url, format_mobile_digest,
    normalized_hash,
};
use futures::stream::{self, StreamExt};
use matcher::{MatchDecision, ProfileConfig, evaluate_job};
use std::collections::HashSet;
use std::path::Path;
use storage::{
    JobFeedFilter, SourceUpsert, connect_pool, list_job_cards, list_updated_channels,
    mark_source_result, save_evaluated_job, upsert_source,
};
use uuid::Uuid;

pub async fn run_ingest(root: &Path, use_fixtures: bool) -> Result<()> {
    let profile = ProfileConfig::load_from_path(root.join("contracts/profile.toml"))?;
    let registry = SourcesRegistry::load_from_path(root.join("contracts/sources.toml"))?;
    let raw_jobs = collect_jobs(root, &registry, use_fixtures).await?;

    let now = Utc::now();
    let mut accepted = 0usize;
    let mut rejected = 0usize;

    if let Ok(db_url) = std::env::var("DATABASE_URL")
        && !db_url.trim().is_empty()
    {
        let pool = connect_pool(&db_url).await?;
        let mut source_ids = std::collections::HashMap::new();
        for src in registry.enabled_sources() {
            let sid = upsert_source(
                &pool,
                SourceUpsert {
                    slug: &src.slug,
                    name: &src.name,
                    category: &src.category,
                    url: &src.url,
                    public_url: &src.public_url,
                    region_hint: src.region_hint.as_deref(),
                    enabled: src.enabled,
                },
            )
            .await?;
            source_ids.insert(src.slug.clone(), sid);
        }

        for raw in &raw_jobs {
            let decision = evaluate_job(raw, &profile, now);
            if let Some(&sid) = source_ids.get(&raw.source_slug) {
                let saved = save_evaluated_job(&pool, sid, raw, &decision).await?;
                if saved {
                    accepted += 1;
                } else {
                    rejected += 1;
                }
            }
        }
        for sid in source_ids.values() {
            let _ = mark_source_result(&pool, *sid, None).await;
        }
        println!(
            "Ingest persisted to PostgreSQL | raw={} matched={} filtered_or_dup={}",
            raw_jobs.len(),
            accepted,
            rejected
        );
    } else {
        for raw in &raw_jobs {
            match evaluate_job(raw, &profile, now) {
                MatchDecision::Accepted(_) => accepted += 1,
                MatchDecision::Rejected { .. } => rejected += 1,
            }
        }
        println!(
            "Ingest dry-run (no DATABASE_URL) | raw={} matched={} filtered={}",
            raw_jobs.len(),
            accepted,
            rejected
        );
    }

    Ok(())
}

pub async fn run_digest(root: &Path, hours: i64, use_fixtures: bool) -> Result<()> {
    let profile = ProfileConfig::load_from_path(root.join("contracts/profile.toml"))?;
    let registry = SourcesRegistry::load_from_path(root.join("contracts/sources.toml"))?;

    if !use_fixtures
        && let Ok(db_url) = std::env::var("DATABASE_URL")
        && !db_url.trim().is_empty()
    {
        let pool = connect_pool(&db_url).await?;
        let cards = list_job_cards(
            &pool,
            &JobFeedFilter {
                window_hours: hours,
                ..Default::default()
            },
        )
        .await?;
        let channels = list_updated_channels(&pool, 2).await?;
        println!("{}", format_mobile_digest(&cards, &channels));
        return Ok(());
    }

    let raw_jobs = collect_jobs(root, &registry, use_fixtures).await?;
    let now = Utc::now();
    let mut seen_hashes = HashSet::new();
    let mut cards = Vec::new();

    for raw in raw_jobs {
        let hash = normalized_hash(&raw.title, &raw.company, &raw.description_text);
        if !seen_hashes.insert(hash) {
            continue;
        }
        if let MatchDecision::Accepted(eval) = evaluate_job(&raw, &profile, now) {
            let age_hours = now.signed_duration_since(raw.published_at).num_hours();
            if age_hours > hours {
                continue;
            }
            cards.push(JobCard {
                id: Uuid::new_v4(),
                title: raw.title,
                company: raw.company,
                location_label: eval.location_label,
                location_scope: eval.location_scope,
                work_mode: eval.work_mode,
                area: eval.area,
                match_level: eval.match_level,
                fit_score: eval.fit_score,
                req_summary: eval.req_summary,
                match_reason: eval.match_reason,
                matched_skills: eval.matched_skills,
                url_direct: canonicalize_url(&raw.url),
                source_name: raw.source_name,
                published_at: raw.published_at,
                is_last_24h: eval.is_last_24h,
                deadline_label: raw.deadline_at.map(|d| d.format("%d/%m").to_string()),
                action_state: UserActionState::Inbox,
            });
        }
    }

    cards.sort_by_key(|a| std::cmp::Reverse(a.fit_score));
    let channels: Vec<ChannelStatus> = registry
        .enabled_sources()
        .take(2)
        .map(|s| ChannelStatus {
            name: s.name.clone(),
            public_url: s.public_url.clone(),
            last_success_at: Some(now),
        })
        .collect();

    println!("{}", format_mobile_digest(&cards, &channels));
    Ok(())
}

pub async fn build_api_state(root: &Path, use_fixtures: bool) -> Result<api::AppState> {
    if !use_fixtures
        && let Ok(db_url) = std::env::var("DATABASE_URL")
        && !db_url.trim().is_empty()
    {
        let pool = connect_pool(&db_url).await?;
        return Ok(api::AppState::with_postgres(pool));
    }

    let profile = ProfileConfig::load_from_path(root.join("contracts/profile.toml"))?;
    let registry = SourcesRegistry::load_from_path(root.join("contracts/sources.toml"))?;
    let now = Utc::now();

    let channels: Vec<ChannelStatus> = registry
        .enabled_sources()
        .map(|s| ChannelStatus {
            name: s.name.clone(),
            public_url: s.public_url.clone(),
            last_success_at: Some(now),
        })
        .collect();

    if use_fixtures {
        let raw_jobs = collect_jobs(root, &registry, true).await?;
        let cards = evaluate_to_cards(raw_jobs, &profile, now);
        return Ok(api::AppState::in_memory(cards, channels));
    }

    let state = api::AppState::in_memory(Vec::new(), channels);
    let bg_state = state.clone();
    let root_buf = root.to_path_buf();
    tokio::spawn(async move {
        match collect_jobs(&root_buf, &registry, false).await {
            Ok(raw_jobs) => {
                let cards = evaluate_to_cards(raw_jobs, &profile, Utc::now());
                let count = cards.len();
                if let Ok(mut guard) = bg_state.memory_jobs.write() {
                    *guard = cards;
                }
                tracing::info!("Background live ingest loaded {count} matched internship cards");
            }
            Err(err) => {
                tracing::warn!("Background live ingest failed: {err}");
            }
        }
    });

    Ok(state)
}

fn evaluate_to_cards(
    raw_jobs: Vec<RawJob>,
    profile: &ProfileConfig,
    now: chrono::DateTime<Utc>,
) -> Vec<JobCard> {
    let mut seen_hashes = HashSet::new();
    let mut cards = Vec::new();

    for raw in raw_jobs {
        let hash = normalized_hash(&raw.title, &raw.company, &raw.description_text);
        if !seen_hashes.insert(hash) {
            continue;
        }
        if let MatchDecision::Accepted(eval) = evaluate_job(&raw, profile, now) {
            cards.push(JobCard {
                id: Uuid::new_v4(),
                title: raw.title,
                company: raw.company,
                location_label: eval.location_label,
                location_scope: eval.location_scope,
                work_mode: eval.work_mode,
                area: eval.area,
                match_level: eval.match_level,
                fit_score: eval.fit_score,
                req_summary: eval.req_summary,
                match_reason: eval.match_reason,
                matched_skills: eval.matched_skills,
                url_direct: canonicalize_url(&raw.url),
                source_name: raw.source_name,
                published_at: raw.published_at,
                is_last_24h: eval.is_last_24h,
                deadline_label: raw.deadline_at.map(|d| d.format("%d/%m").to_string()),
                action_state: UserActionState::Inbox,
            });
        }
    }
    cards.sort_by_key(|a| std::cmp::Reverse(a.fit_score));
    cards
}

async fn collect_jobs(
    root: &Path,
    registry: &SourcesRegistry,
    use_fixtures: bool,
) -> Result<Vec<RawJob>> {
    if use_fixtures {
        return load_fixture_jobs(root, registry);
    }

    let client = build_http_client()?;
    let opts = FetchOptions {
        github_token: std::env::var("GITHUB_TOKEN").ok(),
    };
    let specs: Vec<SourceSpec> = registry.enabled_sources().cloned().collect();

    let results = stream::iter(specs)
        .map(|spec| {
            let client = client.clone();
            let opts = opts.clone();
            async move {
                match fetch_source(&client, &spec, &opts).await {
                    Ok(jobs) => jobs,
                    Err(err) => {
                        tracing::warn!(source = %spec.slug, error = %err, "connector fetch failed");
                        Vec::new()
                    }
                }
            }
        })
        .buffer_unordered(4)
        .collect::<Vec<_>>()
        .await;

    Ok(results.into_iter().flatten().collect())
}

fn load_fixture_jobs(root: &Path, registry: &SourcesRegistry) -> Result<Vec<RawJob>> {
    let mut jobs = Vec::new();
    let find_spec = |slug: &str| registry.sources.iter().find(|s| s.slug == slug);

    if let Some(spec) = find_spec("github-backend-br") {
        let raw = std::fs::read_to_string(root.join("fixtures/github/issues_sample.json"))?;
        jobs.extend(connectors::github::parse_issues(&raw, spec)?);
    }
    if let Some(spec) = find_spec("asserti-mural") {
        let raw = std::fs::read_to_string(root.join("fixtures/asserti/posts_sample.json"))?;
        jobs.extend(connectors::asserti::parse_wp_posts(&raw, spec)?);
    }
    if let Some(spec) = find_spec("bluesky-estagio-ti") {
        let raw = std::fs::read_to_string(root.join("fixtures/bluesky/search_sample.json"))?;
        jobs.extend(connectors::bluesky::parse_search_response(&raw, spec)?);
    }
    if let Some(spec) = find_spec("regional-dsin") {
        let raw = std::fs::read_to_string(root.join("fixtures/gupy/jobs_sample.json"))?;
        jobs.extend(connectors::gupy::parse_gupy_jobs(&raw, spec)?);
    }

    Ok(jobs)
}
