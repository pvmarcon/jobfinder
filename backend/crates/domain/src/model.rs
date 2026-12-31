use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum MatchLevel {
    Alto,
    Medio,
    Baixo,
}

impl MatchLevel {
    pub fn label_pt(self) -> &'static str {
        match self {
            Self::Alto => "ALTO",
            Self::Medio => "MÉDIO",
            Self::Baixo => "BAIXO",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocationScope {
    RemoteBr,
    MariliaRegion,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkMode {
    Remote,
    Hybrid,
    Onsite,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItArea {
    Dev,
    InfraDevops,
    Support,
    DataAi,
    OtherIt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserActionState {
    Inbox,
    Saved,
    Applied,
    Dismissed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawJob {
    pub source_slug: String,
    pub source_name: String,
    pub external_id: String,
    pub url: String,
    pub title: String,
    pub company: String,
    pub location_raw: String,
    pub region_hint: Option<String>,
    pub description_text: String,
    pub published_at: DateTime<Utc>,
    pub deadline_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobCard {
    pub id: Uuid,
    pub title: String,
    pub company: String,
    pub location_label: String,
    pub location_scope: LocationScope,
    pub work_mode: WorkMode,
    pub area: ItArea,
    pub match_level: MatchLevel,
    pub fit_score: u8,
    pub req_summary: String,
    pub match_reason: String,
    pub matched_skills: Vec<String>,
    pub url_direct: String,
    pub source_name: String,
    pub published_at: DateTime<Utc>,
    pub is_last_24h: bool,
    pub deadline_label: Option<String>,
    pub action_state: UserActionState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelStatus {
    pub name: String,
    pub public_url: String,
    pub last_success_at: Option<DateTime<Utc>>,
}
