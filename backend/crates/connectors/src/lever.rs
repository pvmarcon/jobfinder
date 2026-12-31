use crate::asserti::html_to_plain_text;
use crate::{ConnectorError, SourceSpec};
use chrono::{DateTime, Utc};
use domain::{RawJob, canonicalize_url};
use reqwest::Client;
use serde::Deserialize;
use url::Url;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LeverPosting {
    id: String,
    text: String,
    created_at: Option<i64>,
    hosted_url: String,
    workplace_type: Option<String>,
    categories: Option<LeverCategories>,
    #[serde(default)]
    description_plain: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    additional_plain: String,
}

#[derive(Debug, Deserialize)]
struct LeverCategories {
    location: Option<String>,
    commitment: Option<String>,
    team: Option<String>,
}

/// Fetches postings from the public Lever Postings API (`mode=json`).
pub async fn fetch(client: &Client, spec: &SourceSpec) -> Result<Vec<RawJob>, ConnectorError> {
    let Some(company) = extract_company_slug(&spec.url) else {
        tracing::warn!(source = %spec.slug, url = %spec.url, "unable to extract lever company slug");
        return Ok(Vec::new());
    };

    let endpoint = format!("https://api.lever.co/v0/postings/{company}");
    let body = client
        .get(&endpoint)
        .query(&[("mode", "json")])
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;

    parse_postings(&body, spec)
}

pub fn parse_postings(json_body: &str, spec: &SourceSpec) -> Result<Vec<RawJob>, ConnectorError> {
    let postings: Vec<LeverPosting> = serde_json::from_str(json_body)?;
    let mut jobs = Vec::with_capacity(postings.len());

    for item in postings {
        let location_raw = build_location(
            item.categories.as_ref().and_then(|c| c.location.as_deref()),
            item.workplace_type.as_deref(),
        );

        let mut desc_parts = Vec::new();
        let main_desc = if !item.description_plain.trim().is_empty() {
            item.description_plain.trim().to_string()
        } else {
            html_to_plain_text(&item.description)
        };
        if !main_desc.is_empty() {
            desc_parts.push(main_desc);
        }
        if !item.additional_plain.trim().is_empty() {
            desc_parts.push(item.additional_plain.trim().to_string());
        }
        if let Some(cats) = &item.categories {
            for extra in [&cats.commitment, &cats.team].into_iter().flatten() {
                let trimmed = extra.trim();
                if !trimmed.is_empty() {
                    desc_parts.push(trimmed.to_string());
                }
            }
        }

        let published_at = item
            .created_at
            .and_then(DateTime::from_timestamp_millis)
            .unwrap_or_else(Utc::now);

        jobs.push(RawJob {
            source_slug: spec.slug.clone(),
            source_name: spec.name.clone(),
            external_id: item.id,
            url: canonicalize_url(&item.hosted_url),
            title: item.text.trim().to_string(),
            company: spec.name.clone(),
            location_raw,
            region_hint: spec.region_hint.clone(),
            description_text: desc_parts.join(" "),
            published_at,
            deadline_at: None,
        });
    }

    Ok(jobs)
}

fn build_location(location: Option<&str>, workplace_type: Option<&str>) -> String {
    let mut parts = Vec::new();
    if let Some(loc) = location.map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(loc.to_string());
    }
    if let Some(wt) = workplace_type.map(str::trim) {
        let label = match wt.to_ascii_lowercase().as_str() {
            "remote" => Some("Remoto"),
            "hybrid" => Some("Híbrido"),
            "onsite" | "on-site" => Some("Presencial"),
            _ => None,
        };
        if let Some(l) = label
            && !parts
                .iter()
                .any(|p| p.to_ascii_lowercase().contains(&l.to_ascii_lowercase()))
        {
            parts.push(l.to_string());
        }
    }
    parts.join(" - ")
}

fn extract_company_slug(raw_url: &str) -> Option<String> {
    let parsed = Url::parse(raw_url.trim()).ok()?;
    let segments: Vec<&str> = parsed.path_segments()?.filter(|s| !s.is_empty()).collect();
    if parsed.host_str() == Some("api.lever.co") {
        // Expected: /v0/postings/{company}
        if segments.len() >= 3 && segments[0] == "v0" && segments[1] == "postings" {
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
    fn extracts_lever_company_slug_from_board_or_api_urls() {
        assert_eq!(
            extract_company_slug("https://jobs.lever.co/fintechbr"),
            Some("fintechbr".to_string())
        );
        assert_eq!(
            extract_company_slug("https://api.lever.co/v0/postings/fintechbr?mode=json"),
            Some("fintechbr".to_string())
        );
    }

    #[test]
    fn parses_lever_postings_fixture_offline() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/lever/postings_sample.json");
        let raw = std::fs::read_to_string(fixture).expect("fixture must exist");
        let spec = SourceSpec {
            slug: "lever-fintechbr".into(),
            name: "FintechBR".into(),
            category: "ats_lever".into(),
            url: "https://jobs.lever.co/fintechbr".into(),
            public_url: "https://jobs.lever.co/fintechbr".into(),
            region_hint: None,
            enabled: true,
            poll_interval_minutes: 360,
            queries: vec![],
        };

        let jobs = parse_postings(&raw, &spec).expect("must parse");
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].external_id, "b9f8c2a1-1122-4455-8899-abcdef123456");
        assert_eq!(jobs[0].location_raw, "Brasil - Remoto");
        assert_eq!(
            jobs[0].url,
            "https://jobs.lever.co/fintechbr/b9f8c2a1-1122-4455-8899-abcdef123456"
        );
        assert_eq!(jobs[0].published_at.timestamp_millis(), 1_798_711_200_000);
        assert!(jobs[0].description_text.contains("Docker"));
    }
}
