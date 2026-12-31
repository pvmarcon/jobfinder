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
#[serde(default)]
pub struct WindowSection {
    pub max_age_days: i64,
    pub priority_hours: i64,
}

impl Default for WindowSection {
    fn default() -> Self {
        Self {
            max_age_days: 7,
            priority_hours: 24,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct LocationSection {
    #[serde(default = "default_true")]
    pub accept_remote_brazil: bool,
    #[serde(default)]
    pub regional_state: String,
    #[serde(default)]
    pub regional_cities: Vec<String>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Deserialize)]
pub struct FiltersSection {
    #[serde(default)]
    pub include_level_keywords: Vec<String>,
    #[serde(default)]
    pub exclude_seniority_keywords: Vec<String>,
    #[serde(default)]
    pub priority_areas: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct ThresholdsSection {
    pub high_min_score: u8,
    pub medium_min_score: u8,
}

impl Default for ThresholdsSection {
    fn default() -> Self {
        Self {
            high_min_score: 65,
            medium_min_score: 35,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct SkillRule {
    pub name: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    pub weight: u8,
    #[serde(default)]
    pub area: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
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
