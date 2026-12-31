use crate::asserti::html_to_plain_text;
use crate::{ConnectorError, SourceSpec};
use chrono::{DateTime, Utc};
use domain::{RawJob, canonicalize_url};
use reqwest::Client;
use serde::Deserialize;
use url::Url;

#[derive(Debug, Deserialize)]
struct GreenhouseJobsResponse {
    #[serde(default)]
    jobs: Vec<GreenhouseJob>,
}

#[derive(Debug, Deserialize)]
struct GreenhouseJob {
    id: u64,
    title: String,
    absolute_url: String,
    location: Option<GreenhouseLocation>,
    updated_at: Option<DateTime<Utc>>,
    first_published: Option<DateTime<Utc>>,
    #[serde(default)]
    content: String,
    company_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GreenhouseLocation {
    #[serde(default)]
    name: String,
}

/// Fetches jobs from the public Greenhouse Job Board API.
pub async fn fetch(client: &Client, spec: &SourceSpec) -> Result<Vec<RawJob>, ConnectorError> {
    let Some(token) = extract_board_token(&spec.url) else {
        tracing::warn!(source = %spec.slug, url = %spec.url, "unable to extract greenhouse board token");
        return Ok(Vec::new());
    };

    let endpoint = format!("https://boards-api.greenhouse.io/v1/boards/{token}/jobs");
    let body = client
        .get(&endpoint)
        .query(&[("content", "true")])
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;

    parse_jobs(&body, spec)
}

pub fn parse_jobs(json_body: &str, spec: &SourceSpec) -> Result<Vec<RawJob>, ConnectorError> {
    let parsed: GreenhouseJobsResponse = serde_json::from_str(json_body)?;
    let mut jobs = Vec::with_capacity(parsed.jobs.len());

    for item in parsed.jobs {
        let company = item
            .company_name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(ToString::to_string)
            .unwrap_or_else(|| spec.name.clone());

        let location_raw = item
            .location
            .map(|loc| loc.name.trim().to_string())
            .unwrap_or_default();

        let description_text = html_to_plain_text(&item.content);
        let published_at = item
            .first_published
            .or(item.updated_at)
            .unwrap_or_else(Utc::now);

        jobs.push(RawJob {
            source_slug: spec.slug.clone(),
            source_name: spec.name.clone(),
            external_id: item.id.to_string(),
            url: canonicalize_url(&item.absolute_url),
            title: item.title.trim().to_string(),
            company,
            location_raw,
            region_hint: spec.region_hint.clone(),
            description_text,
            published_at,
            deadline_at: None,
        });
    }

    Ok(jobs)
}

fn extract_board_token(raw_url: &str) -> Option<String> {
    let parsed = Url::parse(raw_url.trim()).ok()?;
    let segments: Vec<&str> = parsed.path_segments()?.filter(|s| !s.is_empty()).collect();
    if parsed.host_str() == Some("boards-api.greenhouse.io") {
        // Expected: /v1/boards/{token}/jobs
        if segments.len() >= 3 && segments[0] == "v1" && segments[1] == "boards" {
            return Some(segments[2].to_string());
        }
    }
    segments.first().map(|s| (*s).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn extracts_greenhouse_token_from_board_or_api_urls() {
        assert_eq!(
            extract_board_token("https://boards.greenhouse.io/cloudbr"),
            Some("cloudbr".to_string())
        );
        assert_eq!(
            extract_board_token(
                "https://boards-api.greenhouse.io/v1/boards/cloudbr/jobs?content=true"
            ),
            Some("cloudbr".to_string())
        );
    }

    #[test]
    fn parses_greenhouse_jobs_fixture_offline() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/greenhouse/jobs_sample.json");
        let raw = std::fs::read_to_string(fixture).expect("fixture must exist");
        let spec = SourceSpec {
            slug: "greenhouse-cloudbr".into(),
            name: "CloudBR (Greenhouse)".into(),
            category: "ats_greenhouse".into(),
            url: "https://boards.greenhouse.io/cloudbr".into(),
            public_url: "https://boards.greenhouse.io/cloudbr".into(),
            region_hint: None,
            enabled: true,
            poll_interval_minutes: 360,
            queries: vec![],
        };

        let jobs = parse_jobs(&raw, &spec).expect("must parse");
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].external_id, "445566");
        assert_eq!(jobs[0].company, "CloudBR Tech");
        assert_eq!(jobs[0].location_raw, "Remote - Brazil");
        assert_eq!(
            jobs[0].url,
            "https://boards.greenhouse.io/cloudbr/jobs/445566?gh_jid=445566"
        );
        assert!(jobs[0].description_text.contains("Python, Docker"));
        assert!(!jobs[0].description_text.contains("<strong>"));
    }
}
