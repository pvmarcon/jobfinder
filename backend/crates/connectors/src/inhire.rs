use crate::{ConnectorError, SourceSpec};
use chrono::Utc;
use domain::{RawJob, canonicalize_url};
use reqwest::Client;
use serde::Deserialize;
use url::Url;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct InHirePagesResponse {
    tenant_name: Option<String>,
    #[serde(default)]
    jobs_page: Option<Vec<InHireJob>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct InHireJob {
    job_id: String,
    display_name: String,
    workplace_type: Option<String>,
    location: Option<String>,
    status: Option<String>,
}

/// Fetches public career page jobs from the InHire API (`X-Tenant` header).
pub async fn fetch(client: &Client, spec: &SourceSpec) -> Result<Vec<RawJob>, ConnectorError> {
    let Some(slug) = extract_tenant_slug(&spec.url) else {
        tracing::warn!(source = %spec.slug, url = %spec.url, "unable to extract inhire tenant slug");
        return Ok(Vec::new());
    };
    let body = client
        .get("https://api.inhire.app/job-posts/public/pages")
        .header("X-Tenant", &slug)
        .header("Accept", "application/json")
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    parse_pages(&body, spec, &slug)
}

pub fn parse_pages(
    json_body: &str,
    spec: &SourceSpec,
    tenant_slug: &str,
) -> Result<Vec<RawJob>, ConnectorError> {
    let value: serde_json::Value = serde_json::from_str(json_body)?;
    if value.as_array().is_some_and(Vec::is_empty) {
        return Ok(Vec::new());
    }
    let pages: InHirePagesResponse = serde_json::from_value(value)?;
    let tenant = pages
        .tenant_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let company = tenant.unwrap_or(&spec.name).to_string();

    let mut jobs = Vec::new();
    for item in pages.jobs_page.unwrap_or_default() {
        let inactive = item.status.as_deref().is_some_and(|s| {
            matches!(
                s.trim().to_ascii_lowercase().as_str(),
                "closed" | "inactive" | "archived" | "cancelled" | "canceled"
            )
        });
        let (job_id, title) = (item.job_id.trim(), item.display_name.trim());
        if inactive || job_id.is_empty() || title.is_empty() {
            continue;
        }
        let raw_url = format!(
            "https://{tenant_slug}.inhire.app/vagas/{job_id}/{}",
            slugify_ascii(title)
        );
        let clean_url = canonicalize_url(raw_url.trim_end_matches('/'));
        let location_raw = build_location(item.location.as_deref(), item.workplace_type.as_deref());
        jobs.push(RawJob {
            source_slug: spec.slug.clone(),
            source_name: spec.name.clone(),
            external_id: job_id.to_string(),
            url: clean_url,
            title: title.to_string(),
            company: company.clone(),
            location_raw: location_raw.clone(),
            region_hint: spec.region_hint.clone(),
            description_text: location_raw,
            published_at: Utc::now(),
            deadline_at: None,
        });
    }
    Ok(jobs)
}

fn build_location(location: Option<&str>, workplace_type: Option<&str>) -> String {
    let mut parts = Vec::new();
    if let Some(loc) = location.map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(loc);
    }
    if let Some(wt) = workplace_type.map(str::trim) {
        let label = match wt.to_ascii_lowercase().as_str() {
            "remote" => "Remoto",
            "hybrid" => "Híbrido",
            "onsite" | "on-site" | "presencial" => "Presencial",
            _ => "",
        };
        if !label.is_empty() && !parts.iter().any(|p| p.eq_ignore_ascii_case(label)) {
            parts.push(label);
        }
    }
    parts.join(" - ")
}

fn extract_tenant_slug(raw_url: &str) -> Option<String> {
    let host = Url::parse(raw_url.trim())
        .ok()?
        .host_str()?
        .to_ascii_lowercase();
    let slug = host.strip_suffix(".inhire.app")?.trim();
    (!slug.is_empty() && slug != "api").then(|| slug.to_string())
}

fn slugify_ascii(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut sep = true;
    for ch in input.to_lowercase().chars() {
        let folded = match ch {
            'a'..='z' | '0'..='9' => Some(ch),
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => Some('a'),
            'é' | 'è' | 'ê' | 'ë' => Some('e'),
            'í' | 'ì' | 'î' | 'ï' => Some('i'),
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => Some('o'),
            'ú' | 'ù' | 'û' | 'ü' => Some('u'),
            'ç' => Some('c'),
            'ñ' => Some('n'),
            'ý' | 'ÿ' => Some('y'),
            _ => None,
        };
        if let Some(a) = folded {
            out.push(a);
            sep = false;
        } else if !sep {
            out.push('-');
            sep = true;
        }
    }
    out.trim_matches('-').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn parses_inhire_pages_and_empty_array_offline() {
        let spec: SourceSpec = toml::from_str(
            "slug='inhire-olist'\nname='Olist (InHire)'\ncategory='ats_inhire'\n\
             url='https://olist.inhire.app'\npublic_url='https://olist.inhire.app'\n\
             enabled=true\npoll_interval_minutes=360",
        )
        .expect("spec");
        assert_eq!(extract_tenant_slug(&spec.url).as_deref(), Some("olist"));
        assert_eq!(extract_tenant_slug("https://api.inhire.app"), None);
        assert!(parse_pages("[]", &spec, "olist").expect("empty").is_empty());

        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/inhire/pages_sample.json");
        let raw = std::fs::read_to_string(fixture).expect("fixture must exist");
        let jobs = parse_pages(&raw, &spec, "olist").expect("must parse");
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].company, "Olist");
        assert_eq!(jobs[0].location_raw, "Brasil - Remoto");
        assert_eq!(
            jobs[0].url,
            "https://olist.inhire.app/vagas/a1b2c3d4-1111-2222-3333-444455556666/estagio-em-engenharia-de-software-backend"
        );
    }
}
