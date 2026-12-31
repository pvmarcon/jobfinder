use crate::{ConnectorError, SourceSpec};
use chrono::{DateTime, Duration, Utc};
use domain::{RawJob, canonicalize_url};
use reqwest::Client;
use serde::Deserialize;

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

pub async fn fetch(
    client: &Client,
    spec: &SourceSpec,
    github_token: Option<&str>,
) -> Result<Vec<RawJob>, ConnectorError> {
    let since = (Utc::now() - Duration::days(7)).to_rfc3339();
    let mut req = client
        .get(&spec.url)
        .query(&[("state", "open"), ("per_page", "50"), ("since", &since)])
        .header("Accept", "application/vnd.github+json");

    if let Some(token) = github_token.filter(|t| !t.trim().is_empty()) {
        req = req.bearer_auth(token);
    }

    let body = req.send().await?.error_for_status()?.text().await?;
    parse_issues(&body, spec)
}

pub fn parse_issues(json_body: &str, spec: &SourceSpec) -> Result<Vec<RawJob>, ConnectorError> {
    let issues: Vec<GithubIssue> = serde_json::from_str(json_body)?;
    let mut jobs = Vec::with_capacity(issues.len());

    for issue in issues {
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
    if inner.is_empty() {
        None
    } else {
        Some(inner.to_string())
    }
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
    fn parses_github_issues_fixture_offline() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/github/issues_sample.json");
        let raw = std::fs::read_to_string(fixture).expect("fixture must exist");
        let spec = SourceSpec {
            slug: "github-backend-br".into(),
            name: "GitHub backend-br/vagas".into(),
            category: "github_issues".into(),
            url: "https://api.github.com/repos/backend-br/vagas/issues".into(),
            public_url: "https://github.com/backend-br/vagas/issues".into(),
            region_hint: None,
            enabled: true,
            poll_interval_minutes: 120,
            queries: vec![],
        };

        let jobs = parse_issues(&raw, &spec).expect("must parse");
        assert_eq!(jobs.len(), 2);
        assert_eq!(jobs[0].company, "Acme Tech");
        assert_eq!(
            jobs[0].url,
            "https://github.com/backend-br/vagas/issues/8412"
        );
        assert!(jobs[0].location_raw.contains("Remoto"));
    }
}
