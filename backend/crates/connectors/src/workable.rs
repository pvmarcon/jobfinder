use crate::asserti::html_to_plain_text;
use crate::{ConnectorError, SourceSpec};
use chrono::{DateTime, NaiveDate, Utc};
use domain::{RawJob, canonicalize_url};
use reqwest::Client;
use serde::Deserialize;
use url::Url;

#[derive(Debug, Deserialize)]
struct WorkableWidgetResponse {
    #[serde(default)]
    name: String,
    #[serde(default)]
    jobs: Vec<WorkableJob>,
}

#[derive(Debug, Deserialize)]
struct WorkableJob {
    title: String,
    #[serde(default)]
    shortcode: String,
    #[serde(default)]
    employment_type: String,
    #[serde(default)]
    telecommuting: bool,
    #[serde(default)]
    department: String,
    url: String,
    published_on: Option<String>,
    #[serde(default)]
    city: String,
    #[serde(default)]
    state: String,
    #[serde(default)]
    country: String,
    #[serde(default)]
    description: String,
}

/// Fetches open positions from the public Workable widget API.
pub async fn fetch(client: &Client, spec: &SourceSpec) -> Result<Vec<RawJob>, ConnectorError> {
    let Some(account) = extract_account_slug(&spec.url) else {
        tracing::warn!(source = %spec.slug, url = %spec.url, "unable to extract workable account slug");
        return Ok(Vec::new());
    };

    let endpoint = format!("https://apply.workable.com/api/v1/widget/accounts/{account}");
    let body = client
        .get(&endpoint)
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    parse_jobs(&body, spec)
}

pub fn parse_jobs(json_body: &str, spec: &SourceSpec) -> Result<Vec<RawJob>, ConnectorError> {
    let parsed: WorkableWidgetResponse = serde_json::from_str(json_body)?;
    let company = if parsed.name.trim().is_empty() {
        spec.name.clone()
    } else {
        parsed.name.trim().to_string()
    };

    let mut jobs = Vec::with_capacity(parsed.jobs.len());
    for item in parsed.jobs {
        let clean_url = canonicalize_url(&item.url);
        let external_id = if item.shortcode.trim().is_empty() {
            clean_url.clone()
        } else {
            item.shortcode.trim().to_string()
        };

        let location_raw = build_location(&item);
        let description_text = build_description(&item, &location_raw);
        let published_at = item
            .published_on
            .as_deref()
            .and_then(parse_workable_date)
            .unwrap_or_else(Utc::now);

        jobs.push(RawJob {
            source_slug: spec.slug.clone(),
            source_name: spec.name.clone(),
            external_id,
            url: clean_url,
            title: item.title.trim().to_string(),
            company: company.clone(),
            location_raw,
            region_hint: spec.region_hint.clone(),
            description_text,
            published_at,
            deadline_at: None,
        });
    }

    Ok(jobs)
}

fn build_location(item: &WorkableJob) -> String {
    let mut parts: Vec<String> = [&item.city, &item.state, &item.country]
        .into_iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .collect();
    if item.telecommuting {
        parts.push("Remoto".to_string());
    }
    parts.join(" - ")
}

fn build_description(item: &WorkableJob, location_raw: &str) -> String {
    if !item.description.trim().is_empty() {
        return html_to_plain_text(&item.description);
    }
    [
        item.employment_type.trim(),
        item.department.trim(),
        location_raw.trim(),
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" | ")
}

fn parse_workable_date(raw: &str) -> Option<DateTime<Utc>> {
    let trimmed = raw.trim();
    if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        return Some(dt.with_timezone(&Utc));
    }
    NaiveDate::parse_from_str(trimmed, "%Y-%m-%d")
        .ok()
        .and_then(|date| date.and_hms_opt(0, 0, 0))
        .map(|ndt| DateTime::from_naive_utc_and_offset(ndt, Utc))
}

fn extract_account_slug(raw_url: &str) -> Option<String> {
    let parsed = Url::parse(raw_url.trim()).ok()?;
    let segments: Vec<&str> = parsed.path_segments()?.filter(|s| !s.is_empty()).collect();
    if let ["api", "v1", "widget", "accounts", account, ..] = segments.as_slice() {
        return Some((*account).to_string());
    }
    segments.first().map(|s| (*s).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn extracts_workable_account_from_portal_or_widget_urls() {
        assert_eq!(
            extract_account_slug("https://apply.workable.com/datawave").as_deref(),
            Some("datawave")
        );
        assert_eq!(
            extract_account_slug("https://apply.workable.com/api/v1/widget/accounts/datawave")
                .as_deref(),
            Some("datawave")
        );
    }

    #[test]
    fn parses_workable_jobs_fixture_offline() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/workable/jobs_sample.json");
        let raw = std::fs::read_to_string(fixture).expect("fixture must exist");
        let spec = SourceSpec {
            slug: "workable-datawave".into(),
            name: "DataWave (Workable)".into(),
            category: "ats_workable".into(),
            url: "https://apply.workable.com/datawave".into(),
            public_url: "https://apply.workable.com/datawave".into(),
            region_hint: None,
            enabled: true,
            poll_interval_minutes: 360,
            queries: vec![],
        };

        let jobs = parse_jobs(&raw, &spec).expect("must parse");
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].external_id, "DW9081AB");
        assert_eq!(jobs[0].company, "DataWave Brasil");
        assert_eq!(jobs[0].url, "https://apply.workable.com/j/DW9081AB");
        assert!(jobs[0].location_raw.contains("Remoto") && jobs[0].location_raw.contains("Brazil"));
        assert_eq!(
            jobs[0].published_at.format("%Y-%m-%d").to_string(),
            "2026-12-30"
        );
    }
}
