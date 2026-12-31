use crate::{ConnectorError, SourceSpec};
use chrono::{DateTime, Utc};
use domain::{RawJob, canonicalize_url};
use reqwest::Client;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct BskySearchResponse {
    #[serde(default)]
    posts: Vec<BskyPost>,
}

#[derive(Debug, Deserialize)]
struct BskyPost {
    uri: String,
    author: BskyAuthor,
    record: BskyRecord,
}

#[derive(Debug, Deserialize)]
struct BskyAuthor {
    handle: String,
    #[serde(rename = "displayName")]
    display_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct BskyRecord {
    text: String,
    #[serde(rename = "createdAt")]
    created_at: DateTime<Utc>,
}

pub async fn fetch(client: &Client, spec: &SourceSpec) -> Result<Vec<RawJob>, ConnectorError> {
    let mut all_jobs = Vec::new();
    let queries = if spec.queries.is_empty() {
        vec!["vaga estagio ti remoto".to_string()]
    } else {
        spec.queries.clone()
    };

    for query in queries {
        let resp = client
            .get(&spec.url)
            .query(&[("q", query.as_str()), ("limit", "25"), ("sort", "latest")])
            .send()
            .await?;

        if !resp.status().is_success() {
            tracing::warn!(source = %spec.slug, status = %resp.status(), "bluesky query failed");
            continue;
        }
        let body = resp.text().await?;
        all_jobs.extend(parse_search_response(&body, spec)?);
    }

    Ok(all_jobs)
}

pub fn parse_search_response(
    json_body: &str,
    spec: &SourceSpec,
) -> Result<Vec<RawJob>, ConnectorError> {
    let parsed: BskySearchResponse = serde_json::from_str(json_body)?;
    let mut jobs = Vec::with_capacity(parsed.posts.len());

    for post in parsed.posts {
        let direct_url = extract_first_url(&post.record.text)
            .unwrap_or_else(|| at_uri_to_web_url(&post.author.handle, &post.uri));
        let first_line = post.record.text.lines().next().unwrap_or("Vaga Estágio TI");
        let title = truncate_word_boundary(first_line, 84);
        let company = post
            .author
            .display_name
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| format!("@{}", post.author.handle));

        jobs.push(RawJob {
            source_slug: spec.slug.clone(),
            source_name: spec.name.clone(),
            external_id: post.uri,
            url: canonicalize_url(&direct_url),
            title,
            company,
            location_raw: String::new(),
            region_hint: spec.region_hint.clone(),
            description_text: post.record.text,
            published_at: post.record.created_at,
            deadline_at: None,
        });
    }

    Ok(jobs)
}

fn extract_first_url(text: &str) -> Option<String> {
    text.split_whitespace().find_map(|token| {
        if token.starts_with("https://") || token.starts_with("http://") {
            Some(
                token
                    .trim_end_matches(['.', ',', ')', ']', ';', '!'])
                    .to_string(),
            )
        } else {
            None
        }
    })
}

fn at_uri_to_web_url(handle: &str, uri: &str) -> String {
    let rkey = uri.rsplit('/').next().unwrap_or_default();
    format!("https://bsky.app/profile/{handle}/post/{rkey}")
}

fn truncate_word_boundary(input: &str, max_chars: usize) -> String {
    let trimmed = input.trim();
    if trimmed.chars().count() <= max_chars {
        return trimmed.to_string();
    }
    let slice: String = trimmed.chars().take(max_chars).collect();
    if let Some((head, _)) = slice.rsplit_once(' ')
        && !head.trim().is_empty()
    {
        return format!("{}…", head.trim_end_matches(['.', ',', '!', ';', ':']));
    }
    format!("{slice}…")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn parses_bluesky_search_fixture_offline() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/bluesky/search_sample.json");
        let raw = std::fs::read_to_string(fixture).expect("fixture must exist");
        let spec = SourceSpec {
            slug: "bluesky-estagio-ti".into(),
            name: "Bluesky (estágio TI)".into(),
            category: "social".into(),
            url: "https://public.api.bsky.app/xrpc/app.bsky.feed.searchPosts".into(),
            public_url: "https://bsky.app/search?q=estagio+ti".into(),
            region_hint: None,
            enabled: true,
            poll_interval_minutes: 240,
            queries: vec![],
        };

        let jobs = parse_search_response(&raw, &spec).expect("must parse");
        assert_eq!(jobs.len(), 1);
        assert_eq!(
            jobs[0].url,
            "https://boards.greenhouse.io/cloudbr/jobs/7788"
        );
        assert_eq!(jobs[0].company, "Vagas Dev BR");
    }
}
