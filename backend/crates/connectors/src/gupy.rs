use crate::{ConnectorError, SourceSpec};
use chrono::{DateTime, Utc};
use domain::{RawJob, canonicalize_url};
use reqwest::Client;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct GupyPortalResponse {
    #[serde(default)]
    data: Vec<GupyJob>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GupyJob {
    id: u64,
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    career_page_name: String,
    #[serde(default)]
    city: String,
    #[serde(default)]
    state: String,
    #[serde(default)]
    is_remote_work: bool,
    #[serde(default)]
    workplace_type: String,
    published_date: Option<DateTime<Utc>>,
    application_deadline: Option<DateTime<Utc>>,
    job_url: String,
}

/// Fetches public Gupy portal jobs via `employability-portal.gupy.io/api/v1/jobs`.
/// Only `jobName`, `offset`, and `limit` are supported by the public search endpoint.
pub async fn fetch(client: &Client, spec: &SourceSpec) -> Result<Vec<RawJob>, ConnectorError> {
    let body = if spec.url.contains("employability-portal.gupy.io") {
        client
            .get(&spec.url)
            .header("Accept", "application/json")
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?
    } else {
        let Some(subdomain) = extract_gupy_subdomain(&spec.url) else {
            return Ok(Vec::new());
        };
        let endpoint = "https://employability-portal.gupy.io/api/v1/jobs";
        let query = format!("estagio {subdomain}");
        client
            .get(endpoint)
            .header("Accept", "application/json")
            .query(&[
                ("jobName", query.as_str()),
                ("offset", "0"),
                ("limit", "40"),
            ])
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?
    };

    parse_gupy_jobs(&body, spec)
}

pub fn parse_gupy_jobs(json_body: &str, spec: &SourceSpec) -> Result<Vec<RawJob>, ConnectorError> {
    let parsed: GupyPortalResponse = serde_json::from_str(json_body)?;
    let mut jobs = Vec::with_capacity(parsed.data.len());

    for item in parsed.data {
        let mut loc_parts = Vec::new();
        if !item.city.trim().is_empty() {
            loc_parts.push(item.city.trim().to_string());
        }
        if !item.state.trim().is_empty() {
            loc_parts.push(item.state.trim().to_string());
        }
        if item.is_remote_work || item.workplace_type.eq_ignore_ascii_case("remote") {
            loc_parts.push("Remoto".into());
        } else if item.workplace_type.eq_ignore_ascii_case("hybrid") {
            loc_parts.push("Híbrido".into());
        }

        let company = if item.career_page_name.trim().is_empty() {
            spec.name.clone()
        } else {
            item.career_page_name
        };

        jobs.push(RawJob {
            source_slug: spec.slug.clone(),
            source_name: spec.name.clone(),
            external_id: item.id.to_string(),
            url: canonicalize_url(&item.job_url),
            title: item.name.trim().to_string(),
            company,
            location_raw: loc_parts.join(" - "),
            region_hint: spec.region_hint.clone(),
            description_text: item.description,
            published_at: item.published_date.unwrap_or_else(Utc::now),
            deadline_at: item.application_deadline,
        });
    }

    Ok(jobs)
}

fn extract_gupy_subdomain(url: &str) -> Option<String> {
    let host = url
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .split('/')
        .next()?;
    host.strip_suffix(".gupy.io").map(ToString::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn parses_gupy_regional_fixture_offline() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/gupy/jobs_sample.json");
        let raw = std::fs::read_to_string(fixture).expect("fixture must exist");
        let spec = SourceSpec {
            slug: "regional-dsin".into(),
            name: "DSIN (Marília)".into(),
            category: "regional_company".into(),
            url: "https://dsin.gupy.io".into(),
            public_url: "https://dsin.gupy.io".into(),
            region_hint: Some("Marília-SP".into()),
            enabled: true,
            poll_interval_minutes: 360,
            queries: vec![],
        };

        let jobs = parse_gupy_jobs(&raw, &spec).expect("must parse");
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].company, "DSIN");
        assert_eq!(jobs[0].url, "https://dsin.gupy.io/jobs/771234");
        assert!(jobs[0].location_raw.contains("Marília"));
        assert!(jobs[0].deadline_at.is_some());
    }
}
