pub mod aggregator;
pub mod asserti;
pub mod bluesky;
pub mod github;
pub mod github_search;
pub mod greenhouse;
pub mod gupy;
pub mod inhire;
pub mod lever;
pub mod remotive;
pub mod workable;

use domain::RawJob;
use reqwest::Client;
use serde::Deserialize;
use std::path::Path;
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConnectorError {
    #[error("failed to read sources contract: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to parse sources contract TOML: {0}")]
    ParseToml(#[from] toml::de::Error),
    #[error("failed to parse connector JSON: {0}")]
    ParseJson(#[from] serde_json::Error),
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
}

#[derive(Debug, Clone, Deserialize)]
pub struct SourcesRegistry {
    pub sources: Vec<SourceSpec>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SourceSpec {
    pub slug: String,
    pub name: String,
    pub category: String,
    pub url: String,
    pub public_url: String,
    pub region_hint: Option<String>,
    pub enabled: bool,
    pub poll_interval_minutes: u32,
    #[serde(default)]
    pub queries: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct FetchOptions {
    pub github_token: Option<String>,
}

impl SourcesRegistry {
    pub fn load_from_path(path: impl AsRef<Path>) -> Result<Self, ConnectorError> {
        let raw = std::fs::read_to_string(path)?;
        Ok(toml::from_str(&raw)?)
    }

    pub fn enabled_sources(&self) -> impl Iterator<Item = &SourceSpec> {
        self.sources.iter().filter(|s| s.enabled)
    }
}

pub fn build_http_client() -> Result<Client, ConnectorError> {
    Ok(Client::builder()
        .user_agent(
            "JobFinder/0.1 (+https://github.com/pvmarcon/jobfinder; polite-internship-radar)",
        )
        .timeout(Duration::from_secs(12))
        .build()?)
}

/// Dispatches a source spec to its isolated connector implementation.
pub async fn fetch_source(
    client: &Client,
    spec: &SourceSpec,
    opts: &FetchOptions,
) -> Result<Vec<RawJob>, ConnectorError> {
    match spec.category.as_str() {
        "github_issues" => github::fetch(client, spec, opts.github_token.as_deref()).await,
        "github_search" => github_search::fetch(client, spec, opts.github_token.as_deref()).await,
        "asserti" => asserti::fetch(client, spec).await,
        "social" => bluesky::fetch(client, spec).await,
        "ats_greenhouse" => greenhouse::fetch(client, spec).await,
        "ats_inhire" => inhire::fetch(client, spec).await,
        "ats_lever" => lever::fetch(client, spec).await,
        "ats_workable" => workable::fetch(client, spec).await,
        "remotive_api" => remotive::fetch(client, spec).await,
        "aggregator" => aggregator::fetch(client, spec).await,
        "regional_company" if spec.url.contains(".gupy.io") => gupy::fetch(client, spec).await,
        "ats_gupy" => gupy::fetch(client, spec).await,
        "regional_company" => aggregator::fetch(client, spec).await,
        _ => Ok(Vec::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn loads_declarative_sources_contract() {
        let path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../contracts/sources.toml");
        let registry = SourcesRegistry::load_from_path(path).expect("sources.toml must parse");
        assert!(registry.enabled_sources().count() >= 10);
        assert!(registry.sources.iter().any(|s| s.slug == "asserti-mural"));
        assert!(
            registry
                .sources
                .iter()
                .any(|s| s.slug == "github-backend-br")
        );
        assert!(
            registry
                .sources
                .iter()
                .any(|s| s.category == "ats_greenhouse")
        );
        assert!(registry.sources.iter().any(|s| s.category == "ats_lever"));
        assert!(
            registry
                .sources
                .iter()
                .any(|s| s.category == "ats_workable")
        );
        assert!(registry.sources.iter().any(|s| s.category == "ats_inhire"));
        assert!(
            registry
                .sources
                .iter()
                .any(|s| s.category == "github_search")
        );
        assert!(
            registry
                .sources
                .iter()
                .any(|s| s.category == "remotive_api")
        );
    }
}
