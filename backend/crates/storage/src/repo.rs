use crate::StorageError;
use crate::codec::{
    action_to_str, area_to_str, level_to_str, mode_to_str, scope_to_str, str_to_action,
    str_to_area, str_to_level, str_to_mode, str_to_scope,
};
use chrono::{DateTime, Duration, Utc};
use domain::{
    ChannelStatus, JobCard, LocationScope, MatchLevel, RawJob, UserActionState, canonicalize_url,
    normalized_hash,
};
use matcher::MatchDecision;
use sqlx::{PgPool, Row};
use uuid::Uuid;

#[derive(Debug, Clone, Default)]
pub struct JobFeedFilter {
    pub window_hours: i64,
    pub scope: Option<LocationScope>,
    pub level: Option<MatchLevel>,
    pub include_dismissed: bool,
}

pub struct SourceUpsert<'a> {
    pub slug: &'a str,
    pub name: &'a str,
    pub category: &'a str,
    pub url: &'a str,
    pub public_url: &'a str,
    pub region_hint: Option<&'a str>,
    pub enabled: bool,
}

pub async fn upsert_source(pool: &PgPool, src: SourceUpsert<'_>) -> Result<Uuid, StorageError> {
    let id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO sources (slug, name, category, url, public_url, region_hint, enabled)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        ON CONFLICT (slug) DO UPDATE SET
            name = EXCLUDED.name,
            category = EXCLUDED.category,
            url = EXCLUDED.url,
            public_url = EXCLUDED.public_url,
            region_hint = EXCLUDED.region_hint,
            enabled = EXCLUDED.enabled,
            updated_at = NOW()
        RETURNING id
        "#,
    )
    .bind(src.slug)
    .bind(src.name)
    .bind(src.category)
    .bind(src.url)
    .bind(src.public_url)
    .bind(src.region_hint)
    .bind(src.enabled)
    .fetch_one(pool)
    .await?;

    Ok(id)
}

pub async fn mark_source_result(
    pool: &PgPool,
    source_id: Uuid,
    error: Option<&str>,
) -> Result<(), StorageError> {
    sqlx::query(
        r#"
        UPDATE sources
        SET last_run_at = NOW(),
            last_success_at = CASE WHEN $2::text IS NULL THEN NOW() ELSE last_success_at END,
            last_error = $2,
            updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(source_id)
    .bind(error)
    .execute(pool)
    .await?;
    Ok(())
}

/// Persists an evaluated job idempotently by `(source_id, external_id)` and `raw_hash`.
/// Returns `Ok(true)` if a matched job was inserted/updated, `Ok(false)` if skipped/filtered.
pub async fn save_evaluated_job(
    pool: &PgPool,
    source_id: Uuid,
    raw: &RawJob,
    decision: &MatchDecision,
) -> Result<bool, StorageError> {
    let url_clean = canonicalize_url(&raw.url);
    let raw_hash = normalized_hash(&raw.title, &raw.company, &raw.description_text);

    // Cross-source deduplication: skip if another source already ingested the exact same raw_hash.
    let dup_exists: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM jobs WHERE raw_hash = $1 AND NOT (source_id = $2 AND external_id = $3) LIMIT 1",
    )
    .bind(&raw_hash)
    .bind(source_id)
    .bind(&raw.external_id)
    .fetch_optional(pool)
    .await?;

    if dup_exists.is_some() {
        return Ok(false);
    }

    let (status, filter_reason, scope, mode, area) = match decision {
        MatchDecision::Accepted(eval) => (
            "matched",
            None,
            scope_to_str(eval.location_scope),
            mode_to_str(eval.work_mode),
            area_to_str(eval.area),
        ),
        MatchDecision::Rejected { reason } => (
            "filtered_out",
            Some(reason.as_str()),
            "other",
            "unknown",
            "other_it",
        ),
    };

    let job_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO jobs (
            source_id, external_id, url_direct, url_canonical, title, company,
            location_raw, location_scope, work_mode, area, published_at, deadline_at,
            raw_hash, description_text, status, filter_reason
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
        ON CONFLICT (source_id, external_id) DO UPDATE SET
            url_direct = EXCLUDED.url_direct,
            url_canonical = EXCLUDED.url_canonical,
            title = EXCLUDED.title,
            company = EXCLUDED.company,
            location_raw = EXCLUDED.location_raw,
            location_scope = EXCLUDED.location_scope,
            work_mode = EXCLUDED.work_mode,
            area = EXCLUDED.area,
            deadline_at = EXCLUDED.deadline_at,
            status = EXCLUDED.status,
            filter_reason = EXCLUDED.filter_reason
        RETURNING id
        "#,
    )
    .bind(source_id)
    .bind(&raw.external_id)
    .bind(&url_clean)
    .bind(&url_clean)
    .bind(&raw.title)
    .bind(&raw.company)
    .bind(&raw.location_raw)
    .bind(scope)
    .bind(mode)
    .bind(area)
    .bind(raw.published_at)
    .bind(raw.deadline_at)
    .bind(&raw_hash)
    .bind(&raw.description_text)
    .bind(status)
    .bind(filter_reason)
    .fetch_one(pool)
    .await?;

    if let MatchDecision::Accepted(eval) = decision {
        let matched_json = serde_json::to_value(&eval.matched_skills)?;
        sqlx::query(
            r#"
            INSERT INTO job_matches (
                job_id, match_level, fit_score, req_summary, match_reason,
                matched_skills_json, matcher_mode
            )
            VALUES ($1, $2, $3, $4, $5, $6, 'deterministic')
            ON CONFLICT (job_id) DO UPDATE SET
                match_level = EXCLUDED.match_level,
                fit_score = EXCLUDED.fit_score,
                req_summary = EXCLUDED.req_summary,
                match_reason = EXCLUDED.match_reason,
                matched_skills_json = EXCLUDED.matched_skills_json,
                updated_at = NOW()
            "#,
        )
        .bind(job_id)
        .bind(level_to_str(eval.match_level))
        .bind(i16::from(eval.fit_score))
        .bind(&eval.req_summary)
        .bind(&eval.match_reason)
        .bind(matched_json)
        .execute(pool)
        .await?;
        return Ok(true);
    }

    Ok(false)
}

pub async fn list_job_cards(
    pool: &PgPool,
    filter: &JobFeedFilter,
) -> Result<Vec<JobCard>, StorageError> {
    let cutoff = Utc::now() - Duration::hours(filter.window_hours.max(1));
    let scope_param = filter.scope.map(scope_to_str);
    let level_param = filter.level.map(level_to_str);

    let rows = sqlx::query(
        r#"
        SELECT
            j.id, j.title, j.company, j.location_raw, j.location_scope, j.work_mode, j.area,
            j.url_direct, j.published_at, j.deadline_at,
            s.name AS source_name,
            m.match_level, m.fit_score, m.req_summary, m.match_reason, m.matched_skills_json,
            COALESCE(a.state, 'inbox') AS action_state
        FROM jobs j
        JOIN sources s ON s.id = j.source_id
        JOIN job_matches m ON m.job_id = j.id
        LEFT JOIN user_actions a ON a.job_id = j.id
        WHERE j.status = 'matched'
          AND j.published_at >= $1
          AND ($2::text IS NULL OR j.location_scope = $2)
          AND ($3::text IS NULL OR m.match_level = $3)
          AND ($4::bool OR COALESCE(a.state, 'inbox') <> 'dismissed')
        ORDER BY m.fit_score DESC, j.published_at DESC
        LIMIT 100
        "#,
    )
    .bind(cutoff)
    .bind(scope_param)
    .bind(level_param)
    .bind(filter.include_dismissed)
    .fetch_all(pool)
    .await?;

    let now = Utc::now();
    let mut cards = Vec::with_capacity(rows.len());
    for row in rows {
        let published_at: DateTime<Utc> = row.try_get("published_at")?;
        let deadline_at: Option<DateTime<Utc>> = row.try_get("deadline_at")?;
        let location_scope = str_to_scope(row.try_get::<String, _>("location_scope")?.as_str());
        let location_raw: String = row.try_get("location_raw")?;
        let location_label = match location_scope {
            LocationScope::RemoteBr => "Remoto BR".into(),
            LocationScope::MariliaRegion if !location_raw.trim().is_empty() => location_raw,
            LocationScope::MariliaRegion => "Marília-SP".into(),
            LocationScope::Other => location_raw,
        };
        let skills_val: serde_json::Value = row.try_get("matched_skills_json")?;
        let matched_skills: Vec<String> = serde_json::from_value(skills_val).unwrap_or_default();

        cards.push(JobCard {
            id: row.try_get("id")?,
            title: row.try_get("title")?,
            company: row.try_get("company")?,
            location_label,
            location_scope,
            work_mode: str_to_mode(row.try_get::<String, _>("work_mode")?.as_str()),
            area: str_to_area(row.try_get::<String, _>("area")?.as_str()),
            match_level: str_to_level(row.try_get::<String, _>("match_level")?.as_str()),
            fit_score: row.try_get::<i16, _>("fit_score")?.clamp(0, 100) as u8,
            req_summary: row.try_get("req_summary")?,
            match_reason: row.try_get("match_reason")?,
            matched_skills,
            url_direct: row.try_get("url_direct")?,
            source_name: row.try_get("source_name")?,
            published_at,
            is_last_24h: now.signed_duration_since(published_at) <= Duration::hours(24),
            deadline_label: deadline_at.map(|d| d.format("%d/%m").to_string()),
            action_state: str_to_action(row.try_get::<String, _>("action_state")?.as_str()),
        });
    }

    Ok(cards)
}

pub async fn list_updated_channels(
    pool: &PgPool,
    limit: i64,
) -> Result<Vec<ChannelStatus>, StorageError> {
    let rows = sqlx::query(
        r#"
        SELECT name, public_url, last_success_at
        FROM sources
        WHERE enabled = TRUE
        ORDER BY last_success_at DESC NULLS LAST, name ASC
        LIMIT $1
        "#,
    )
    .bind(limit)
    .fetch_all(pool)
    .await?;

    let mut channels = Vec::with_capacity(rows.len());
    for row in rows {
        channels.push(ChannelStatus {
            name: row.try_get("name")?,
            public_url: row.try_get("public_url")?,
            last_success_at: row.try_get("last_success_at")?,
        });
    }
    Ok(channels)
}

pub async fn set_user_action(
    pool: &PgPool,
    job_id: Uuid,
    state: UserActionState,
    dismiss_reason: Option<&str>,
) -> Result<(), StorageError> {
    sqlx::query(
        r#"
        INSERT INTO user_actions (job_id, state, dismiss_reason, updated_at)
        VALUES ($1, $2, $3, NOW())
        ON CONFLICT (job_id) DO UPDATE SET
            state = EXCLUDED.state,
            dismiss_reason = EXCLUDED.dismiss_reason,
            updated_at = NOW()
        "#,
    )
    .bind(job_id)
    .bind(action_to_str(state))
    .bind(dismiss_reason)
    .execute(pool)
    .await?;
    Ok(())
}
