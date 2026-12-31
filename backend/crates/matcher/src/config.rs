use serde::Deserialize;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("failed to read profile contract: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to parse profile contract TOML: {0}")]
    Parse(#[from] toml::de::Error),
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProfileConfig {
    pub candidate: CandidateSection,
    pub window: WindowSection,
    pub location: LocationSection,
    pub filters: FiltersSection,
    pub thresholds: ThresholdsSection,
    pub skills: Vec<SkillRule>,
    pub bonuses: BonusesSection,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CandidateSection {
    pub name: String,
    pub course: String,
    pub graduation_start_year: u16,
    pub graduation_end_year: u16,
    pub min_accepted_graduation_year: u16,
    pub secondary_education: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WindowSection {
    pub max_age_days: i64,
    pub priority_hours: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LocationSection {
    pub accept_remote_brazil: bool,
    pub regional_state: String,
    pub regional_cities: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FiltersSection {
    pub include_level_keywords: Vec<String>,
    pub exclude_seniority_keywords: Vec<String>,
    pub priority_areas: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ThresholdsSection {
    pub high_min_score: u8,
    pub medium_min_score: u8,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SkillRule {
    pub name: String,
    pub aliases: Vec<String>,
    pub weight: u8,
    pub area: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BonusesSection {
    pub regional_marilia_bonus: u8,
    pub unimar_or_ads_bonus: u8,
    pub certification_bonus: u8,
    pub senai_industrial_bonus: u8,
}

impl ProfileConfig {
    pub fn load_from_path(path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        let raw = std::fs::read_to_string(path)?;
        Ok(toml::from_str(&raw)?)
    }
}
