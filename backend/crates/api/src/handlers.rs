use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use chrono::{Duration, Utc};
use domain::{
    ChannelStatus, ItArea, JobCard, LocationScope, MatchLevel, UserActionState,
    format_mobile_digest,
};
use serde::{Deserialize, Serialize};
use storage::{JobFeedFilter, list_job_cards, list_updated_channels, set_user_action};
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub app_version: &'static str,
    pub api_version: &'static str,
    pub mode: &'static str,
    pub storage: &'static str,
}

#[derive(Debug, Deserialize)]
pub struct JobsQuery {
    pub window: Option<String>,
    pub scope: Option<String>,
    pub level: Option<String>,
    pub area: Option<String>,
    pub q: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct JobsFeedResponse {
    pub jobs: Vec<JobCard>,
    pub updated_channels: Vec<ChannelStatus>,
    pub empty_24h_message: Option<&'static str>,
}

#[derive(Debug, Deserialize)]
pub struct ActionPayload {
    pub state: UserActionState,
    pub dismiss_reason: Option<String>,
}

pub async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        app_version: env!("CARGO_PKG_VERSION"),
        api_version: "v1",
        mode: "deterministic",
        storage: if state.pool.is_some() {
            "postgres"
        } else {
            "memory"
        },
    })
}

pub async fn get_jobs(
    State(state): State<AppState>,
    Query(query): Query<JobsQuery>,
) -> Result<Json<JobsFeedResponse>, (StatusCode, String)> {
    let window_hours = parse_window_hours(query.window.as_deref());
    let scope = parse_scope(query.scope.as_deref());
    let level = parse_level(query.level.as_deref());
    let area = parse_area(query.area.as_deref());
    let search_q = query
        .q
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase);

    let (mut jobs, channels) = if let Some(pool) = &state.pool {
        let filter = JobFeedFilter {
            window_hours,
            scope,
            level,
            include_dismissed: false,
        };
        let cards = list_job_cards(pool, &filter)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        let chans = list_updated_channels(pool, 2)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        (cards, chans)
    } else {
        let cutoff = Utc::now() - Duration::hours(window_hours);
        let guard = state
            .memory_jobs
            .read()
            .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "lock poisoned".into()))?;
        let filtered: Vec<JobCard> = guard
            .iter()
            .filter(|j| j.action_state != UserActionState::Dismissed)
            .filter(|j| j.published_at >= cutoff)
            .filter(|j| scope.is_none_or(|s| j.location_scope == s))
            .filter(|j| level.is_none_or(|l| j.match_level == l))
            .cloned()
            .collect();
        let chans = state.memory_channels.iter().take(2).cloned().collect();
        (filtered, chans)
    };

    if let Some(target_area) = area {
        jobs.retain(|j| j.area == target_area);
    }
    if let Some(needle) = search_q {
        jobs.retain(|j| {
            j.title.to_lowercase().contains(&needle)
                || j.company.to_lowercase().contains(&needle)
                || j.req_summary.to_lowercase().contains(&needle)
                || j.location_label.to_lowercase().contains(&needle)
        });
    }

    let empty_24h_message = if jobs.is_empty() && window_hours <= 24 {
        Some("Sem novidades relevantes nas últimas 24h")
    } else {
        None
    };

    Ok(Json(JobsFeedResponse {
        jobs,
        updated_channels: channels,
        empty_24h_message,
    }))
}

pub async fn get_digest(
    State(state): State<AppState>,
    Query(query): Query<JobsQuery>,
) -> Result<String, (StatusCode, String)> {
    let Json(feed) = get_jobs(State(state), Query(query)).await?;
    Ok(format_mobile_digest(&feed.jobs, &feed.updated_channels))
}

pub async fn get_sources_status(
    State(state): State<AppState>,
) -> Result<Json<Vec<ChannelStatus>>, (StatusCode, String)> {
    if let Some(pool) = &state.pool {
        let chans = list_updated_channels(pool, 20)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        return Ok(Json(chans));
    }
    Ok(Json((*state.memory_channels).clone()))
}

pub async fn post_job_action(
    State(state): State<AppState>,
    Path(job_id): Path<Uuid>,
    Json(payload): Json<ActionPayload>,
) -> Result<StatusCode, (StatusCode, String)> {
    if let Some(pool) = &state.pool {
        set_user_action(
            pool,
            job_id,
            payload.state,
            payload.dismiss_reason.as_deref(),
        )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        return Ok(StatusCode::NO_CONTENT);
    }

    let mut guard = state
        .memory_jobs
        .write()
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "lock poisoned".into()))?;
    if let Some(job) = guard.iter_mut().find(|j| j.id == job_id) {
        job.action_state = payload.state;
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err((StatusCode::NOT_FOUND, "job not found".into()))
    }
}

fn parse_window_hours(raw: Option<&str>) -> i64 {
    match raw {
        Some("7d") | Some("168h") => 168,
        _ => 24,
    }
}

fn parse_scope(raw: Option<&str>) -> Option<LocationScope> {
    match raw {
        Some("remote_br") => Some(LocationScope::RemoteBr),
        Some("marilia_region") => Some(LocationScope::MariliaRegion),
        _ => None,
    }
}

fn parse_level(raw: Option<&str>) -> Option<MatchLevel> {
    match raw.map(str::to_uppercase).as_deref() {
        Some("ALTO") => Some(MatchLevel::Alto),
        Some("MEDIO") | Some("MÉDIO") => Some(MatchLevel::Medio),
        Some("BAIXO") => Some(MatchLevel::Baixo),
        _ => None,
    }
}

fn parse_area(raw: Option<&str>) -> Option<ItArea> {
    match raw {
        Some("dev") => Some(ItArea::Dev),
        Some("infra_devops") => Some(ItArea::InfraDevops),
        Some("support") => Some(ItArea::Support),
        Some("data_ai") => Some(ItArea::DataAi),
        Some("other_it") => Some(ItArea::OtherIt),
        _ => None,
    }
}
