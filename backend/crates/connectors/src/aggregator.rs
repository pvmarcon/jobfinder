use crate::{ConnectorError, SourceSpec};
use chrono::Utc;
use domain::{RawJob, canonicalize_url};
use reqwest::Client;
use scraper::{Html, Selector};
use std::collections::HashSet;
use url::Url;

#[rustfmt::skip]
const LEVEL_KEYWORDS: &[&str] = &[
    "estagio", "estagiario", "estagiaria", "intern", "internship", "trainee", "aprendiz", "vaga",
];

#[rustfmt::skip]
const IT_KEYWORDS: &[&str] = &[
    "desenvolvedor", "desenvolvimento", "programador", "software", "backend", "back-end",
    "frontend", "front-end", "fullstack", "full-stack", "devops", "infraestrutura", "suporte",
    "helpdesk", "help desk", "redes", "sistemas", "dados", "informatica", "computacao",
    "tecnologia", "cloud", "linux", "python", "java", "javascript", "typescript", "react",
    "node", "rust", "sql", "ti", "qa",
];

/// Fetches public HTML job boards and non-Gupy regional company career pages.
pub async fn fetch(client: &Client, spec: &SourceSpec) -> Result<Vec<RawJob>, ConnectorError> {
    let body = client
        .get(&spec.url)
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;

    Ok(parse_html_board(&body, spec))
}

pub fn parse_html_board(html_body: &str, spec: &SourceSpec) -> Vec<RawJob> {
    let Ok(base_url) = Url::parse(spec.url.trim()) else {
        return Vec::new();
    };
    let Ok(anchor_sel) = Selector::parse("a[href]") else {
        return Vec::new();
    };

    let document = Html::parse_document(html_body);
    let base_canonical = canonicalize_url(base_url.as_str());
    let mut seen_urls = HashSet::new();
    let mut jobs = Vec::new();
    let now = Utc::now();

    for anchor in document.select(&anchor_sel) {
        let Some(href) = anchor.value().attr("href").map(str::trim) else {
            continue;
        };
        if href.is_empty()
            || href.starts_with('#')
            || href.starts_with("mailto:")
            || href.starts_with("tel:")
            || href.starts_with("javascript:")
        {
            continue;
        }

        let Ok(resolved) = base_url.join(href) else {
            continue;
        };
        if resolved.scheme() != "http" && resolved.scheme() != "https" {
            continue;
        }

        let clean_url = canonicalize_url(resolved.as_str());
        if clean_url.contains("/noticias/") || clean_url.contains("/noticia/") {
            continue;
        }
        if clean_url == base_canonical || !seen_urls.insert(clean_url.clone()) {
            continue;
        }

        let title = anchor
            .text()
            .collect::<Vec<_>>()
            .join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");

        if !is_job_like_text(&title) {
            continue;
        }

        let normalized = normalize_ascii_lower(&title);
        let location_raw = if normalized.contains("remoto")
            || normalized.contains("remote")
            || normalized.contains("home office")
        {
            "Remoto".to_string()
        } else if let Some(hint) = &spec.region_hint {
            hint.clone()
        } else if spec.slug == "remotar" {
            "Remoto".to_string()
        } else {
            String::new()
        };

        jobs.push(RawJob {
            source_slug: spec.slug.clone(),
            source_name: spec.name.clone(),
            external_id: clean_url.clone(),
            url: clean_url,
            title: title.chars().take(160).collect(),
            company: spec.name.clone(),
            location_raw,
            region_hint: spec.region_hint.clone(),
            description_text: title,
            published_at: now,
            deadline_at: None,
        });
    }

    jobs
}

fn is_job_like_text(text: &str) -> bool {
    if text.split_whitespace().count() < 2 {
        return false;
    }
    let norm = normalize_ascii_lower(text);
    let tokens: Vec<&str> = norm
        .split(|c: char| !c.is_alphanumeric() && c != '-')
        .filter(|t| !t.is_empty())
        .collect();
    let has_level = LEVEL_KEYWORDS
        .iter()
        .any(|kw| tokens.contains(kw) || (kw.contains(' ') && norm.contains(kw)));
    let has_it = IT_KEYWORDS
        .iter()
        .any(|kw| tokens.contains(kw) || (kw.contains(' ') && norm.contains(kw)));
    has_level && has_it
}

fn normalize_ascii_lower(input: &str) -> String {
    input
        .chars()
        .map(|ch| match ch {
            'á' | 'à' | 'ã' | 'â' | 'ä' | 'Á' | 'À' | 'Ã' | 'Â' | 'Ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
            'ó' | 'ò' | 'õ' | 'ô' | 'ö' | 'Ó' | 'Ò' | 'Õ' | 'Ô' | 'Ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
            'ç' | 'Ç' => 'c',
            other => other.to_ascii_lowercase(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn parses_aggregator_html_fixture_offline() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/aggregator/board_sample.html");
        let raw = std::fs::read_to_string(fixture).expect("fixture must exist");
        let spec = SourceSpec {
            slug: "regional-sti3".into(),
            name: "STi3 (Marília)".into(),
            category: "regional_company".into(),
            url: "https://sti3.com.br/trabalhe-conosco".into(),
            public_url: "https://sti3.com.br/trabalhe-conosco".into(),
            region_hint: Some("Marília-SP".into()),
            enabled: true,
            poll_interval_minutes: 360,
            queries: vec![],
        };

        let jobs = parse_html_board(&raw, &spec);
        assert_eq!(jobs.len(), 2);
        assert_eq!(
            jobs[0].url,
            "https://sti3.com.br/vagas/estagio-desenvolvimento-backend-remoto"
        );
        assert_eq!(jobs[0].location_raw, "Remoto");
        assert_eq!(
            jobs[1].url,
            "https://sti3.com.br/vagas/estagiario-suporte-tecnico-marilia/"
        );
        assert_eq!(jobs[1].location_raw, "Marília-SP");
    }
}
