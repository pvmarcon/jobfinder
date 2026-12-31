use crate::{ConnectorError, SourceSpec};
use chrono::{DateTime, Duration, Utc};
use domain::{RawJob, canonicalize_url};
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Debug, Deserialize)]
struct GithubSearchResponse {
    #[serde(default)]
    items: Vec<GithubIssue>,
}

#[derive(Debug, Deserialize)]
struct GithubIssue {
    id: u64,
    title: String,
    html_url: String,
    body: Option<String>,
    created_at: DateTime<Utc>,
    #[serde(default)]
    labels: Vec<GithubLabel>,
    pull_request: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct GithubLabel {
    name: String,
}

/// Fetches open issues across GitHub using the public Issues Search API.
pub async fn fetch(
    client: &Client,
    spec: &SourceSpec,
    github_token: Option<&str>,
) -> Result<Vec<RawJob>, ConnectorError> {
    let since_date = (Utc::now() - Duration::days(7))
        .format("%Y-%m-%d")
        .to_string();
    let queries = if spec.queries.is_empty() {
        vec!["estagio remoto is:issue is:open".to_string()]
    } else {
        spec.queries.clone()
    };

    let mut all_jobs = Vec::new();
    let mut seen_ids = HashSet::new();
    for query in queries {
        let full_query = format!("{query} created:>={since_date}");
        let mut req = client
            .get(&spec.url)
            .query(&[
                ("q", full_query.as_str()),
                ("sort", "created"),
                ("order", "desc"),
                ("per_page", "50"),
            ])
            .header("Accept", "application/vnd.github+json");
        if let Some(token) = github_token.filter(|t| !t.trim().is_empty()) {
            req = req.bearer_auth(token);
        }
        let resp = req.send().await?;
        if !resp.status().is_success() {
            tracing::warn!(source = %spec.slug, status = %resp.status(), "github search failed");
            continue;
        }
        let body = resp.text().await?;
        for job in parse_search_response(&body, spec)? {
            if seen_ids.insert(job.external_id.clone()) {
                all_jobs.push(job);
            }
        }
    }
    Ok(all_jobs)
}

pub fn parse_search_response(
    json_body: &str,
    spec: &SourceSpec,
) -> Result<Vec<RawJob>, ConnectorError> {
    let parsed: GithubSearchResponse = serde_json::from_str(json_body)?;
    let mut jobs = Vec::with_capacity(parsed.items.len());
    for issue in parsed.items {
        if issue.pull_request.is_some() {
            continue;
        }
        let labels_joined = issue
            .labels
            .iter()
            .map(|l| l.name.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        let company = extract_company(&issue.title).unwrap_or_else(|| spec.name.clone());
        let location_raw = extract_bracket_location(&issue.title)
            .map(|l| format!("{l} {labels_joined}"))
            .unwrap_or(labels_joined);
        jobs.push(RawJob {
            source_slug: spec.slug.clone(),
            source_name: spec.name.clone(),
            external_id: issue.id.to_string(),
            url: canonicalize_url(&issue.html_url),
            title: issue.title.trim().to_string(),
            company,
            location_raw: location_raw.trim().to_string(),
            region_hint: spec.region_hint.clone(),
            description_text: issue.body.unwrap_or_default(),
            published_at: issue.created_at,
            deadline_at: None,
        });
    }
    Ok(jobs)
}

fn extract_bracket_location(title: &str) -> Option<String> {
    let start = title.find('[')?;
    let end = title[start + 1..].find(']')?;
    let inner = title[start + 1..start + 1 + end].trim();
    (!inner.is_empty()).then(|| inner.to_string())
}

fn extract_company(title: &str) -> Option<String> {
    for sep in [" na ", " no ", " @ ", " - ", " | "] {
        if let Some((_, right)) = title.rsplit_once(sep) {
            let candidate = right.trim();
            if !candidate.is_empty() && candidate.len() <= 50 {
                return Some(candidate.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn parses_github_search_fixture_offline() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/github/search_sample.json");
        let raw = std::fs::read_to_string(fixture).expect("fixture must exist");
        let spec = SourceSpec {
            slug: "github-search-estagio-br".into(),
            name: "GitHub Search (Estágio BR)".into(),
            category: "github_search".into(),
            url: "https://api.github.com/search/issues".into(),
            public_url: "https://github.com/search?q=estagio+remoto&type=issues".into(),
            region_hint: None,
            enabled: true,
            poll_interval_minutes: 180,
            queries: vec!["estagio remoto is:issue is:open".into()],
        };
        let jobs = parse_search_response(&raw, &spec).expect("must parse");
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].external_id, "120045");
        assert_eq!(jobs[0].company, "TechNova");
        assert_eq!(jobs[0].url, "https://github.com/org-br/vagas/issues/312");
        assert!(
            jobs[0].location_raw.contains("Remoto") && jobs[0].location_raw.contains("Estágio")
        );
    }
}
