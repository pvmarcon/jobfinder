use crate::{ConnectorError, SourceSpec};
use chrono::{DateTime, NaiveDateTime, Utc};
use domain::{RawJob, canonicalize_url};
use reqwest::Client;
use scraper::Html;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct WpPost {
    id: u64,
    date_gmt: String,
    link: String,
    title: WpRendered,
    content: WpRendered,
}

#[derive(Debug, Deserialize)]
struct WpRendered {
    rendered: String,
}

pub async fn fetch(client: &Client, spec: &SourceSpec) -> Result<Vec<RawJob>, ConnectorError> {
    let body = client
        .get(&spec.url)
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    parse_wp_posts(&body, spec)
}

pub fn parse_wp_posts(json_body: &str, spec: &SourceSpec) -> Result<Vec<RawJob>, ConnectorError> {
    let posts: Vec<WpPost> = serde_json::from_str(json_body)?;
    let mut jobs = Vec::with_capacity(posts.len());

    for post in posts {
        let title = html_to_plain_text(&post.title.rendered);
        let description = html_to_plain_text(&post.content.rendered);
        let published_at = parse_wp_gmt(&post.date_gmt).unwrap_or_else(Utc::now);
        let company = extract_company(&title).unwrap_or_else(|| "ASSERTI / Marília".into());

        jobs.push(RawJob {
            source_slug: spec.slug.clone(),
            source_name: spec.name.clone(),
            external_id: post.id.to_string(),
            url: canonicalize_url(&post.link),
            title,
            company,
            location_raw: "Marília-SP".into(),
            region_hint: spec
                .region_hint
                .clone()
                .or_else(|| Some("Marília-SP".into())),
            description_text: description,
            published_at,
            deadline_at: None,
        });
    }

    Ok(jobs)
}

pub fn html_to_plain_text(html_input: &str) -> String {
    let fragment = Html::parse_fragment(html_input);
    fragment
        .root_element()
        .text()
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn parse_wp_gmt(raw: &str) -> Option<DateTime<Utc>> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return Some(dt.with_timezone(&Utc));
    }
    NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M:%S")
        .ok()
        .map(|ndt| DateTime::from_naive_utc_and_offset(ndt, Utc))
}

fn extract_company(title: &str) -> Option<String> {
    for sep in [" – ", " - ", " | ", " na "] {
        if let Some((_, right)) = title.rsplit_once(sep) {
            let trimmed = right.trim();
            if !trimmed.is_empty() && trimmed.len() <= 50 {
                return Some(trimmed.to_string());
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
    fn parses_asserti_wordpress_fixture_offline() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/asserti/posts_sample.json");
        let raw = std::fs::read_to_string(fixture).expect("fixture must exist");
        let spec = SourceSpec {
            slug: "asserti-mural".into(),
            name: "Mural ASSERTI".into(),
            category: "asserti".into(),
            url: "https://asserti.org.br/wp-json/wp/v2/posts?per_page=30".into(),
            public_url: "https://asserti.org.br/category/vagas/".into(),
            region_hint: Some("Marília-SP".into()),
            enabled: true,
            poll_interval_minutes: 240,
            queries: vec![],
        };

        let jobs = parse_wp_posts(&raw, &spec).expect("must parse");
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].company, "Tray / LWSA");
        assert_eq!(
            jobs[0].url,
            "https://asserti.org.br/estagio-dev-backend-marilia/"
        );
        assert!(jobs[0].description_text.contains("Spring Boot"));
    }
}
