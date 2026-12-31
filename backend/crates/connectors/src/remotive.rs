use crate::asserti::html_to_plain_text;
use crate::{ConnectorError, SourceSpec};
use chrono::{DateTime, NaiveDateTime, Utc};
use domain::{RawJob, canonicalize_url};
use reqwest::Client;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct RemotiveResponse {
    #[serde(default)]
    jobs: Vec<RemotiveJob>,
}

#[derive(Debug, Deserialize)]
struct RemotiveJob {
    id: u64,
    url: String,
    title: String,
    company_name: String,
    #[serde(default)]
    candidate_required_location: String,
    publication_date: String,
    #[serde(default)]
    description: String,
}

/// Fetches remote jobs from the public Remotive JSON API.
pub async fn fetch(client: &Client, spec: &SourceSpec) -> Result<Vec<RawJob>, ConnectorError> {
    let body = client
        .get(&spec.url)
        .header("Accept", "application/json")
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;

    parse_jobs(&body, spec)
}

pub fn parse_jobs(json_body: &str, spec: &SourceSpec) -> Result<Vec<RawJob>, ConnectorError> {
    let parsed: RemotiveResponse = serde_json::from_str(json_body)?;
    let mut jobs = Vec::with_capacity(parsed.jobs.len());

    for item in parsed.jobs {
        let company = item.company_name.trim();
        let company = if company.is_empty() {
            spec.name.clone()
        } else {
            company.to_string()
        };

        let description_text = html_to_plain_text(&item.description);
        let published_at = parse_remotive_date(&item.publication_date).unwrap_or_else(Utc::now);

        jobs.push(RawJob {
            source_slug: spec.slug.clone(),
            source_name: spec.name.clone(),
            external_id: item.id.to_string(),
            url: canonicalize_url(&item.url),
            title: item.title.trim().to_string(),
            company,
            location_raw: item.candidate_required_location.trim().to_string(),
            region_hint: spec.region_hint.clone(),
            description_text,
            published_at,
            deadline_at: None,
        });
    }

    Ok(jobs)
}

fn parse_remotive_date(raw: &str) -> Option<DateTime<Utc>> {
    let trimmed = raw.trim();
    if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        return Some(dt.with_timezone(&Utc));
    }
    NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%dT%H:%M:%S")
        .ok()
        .map(|ndt| DateTime::from_naive_utc_and_offset(ndt, Utc))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn parses_remotive_jobs_fixture_offline() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/remotive/jobs_sample.json");
        let raw = std::fs::read_to_string(fixture).expect("fixture must exist");
        let spec = SourceSpec {
            slug: "remotive-intern-dev".into(),
            name: "Remotive (Software Dev Intern)".into(),
            category: "remotive_api".into(),
            url: "https://remotive.com/api/remote-jobs?search=intern".into(),
            public_url: "https://remotive.com/remote-jobs".into(),
            region_hint: None,
            enabled: true,
            poll_interval_minutes: 360,
            queries: vec![],
        };

        let jobs = parse_jobs(&raw, &spec).expect("must parse");
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].external_id, "1984321");
        assert_eq!(jobs[0].company, "RemoteLab LATAM");
        assert_eq!(jobs[0].location_raw, "LATAM / Brazil");
        assert_eq!(
            jobs[0].url,
            "https://remotive.com/remote-jobs/software-dev/software-engineering-intern-1984321"
        );
        assert_eq!(
            jobs[0].published_at.format("%Y-%m-%dT%H:%M:%S").to_string(),
            "2026-12-30T16:45:00"
        );
        assert!(jobs[0].description_text.contains("Rust, TypeScript"));
        assert!(!jobs[0].description_text.contains("<strong>"));
    }
}
