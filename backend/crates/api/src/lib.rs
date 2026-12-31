mod handlers;
pub mod state;

use axum::{
    Router,
    routing::{get, post},
};
use std::net::SocketAddr;
use std::path::PathBuf;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};

pub use state::AppState;

pub fn build_router(state: AppState) -> Router {
    build_router_with_static(state, None)
}

pub fn build_router_with_static(state: AppState, static_dir: Option<PathBuf>) -> Router {
    let router = Router::new()
        .route("/health", get(handlers::health))
        .route("/api/jobs", get(handlers::get_jobs))
        .route("/api/digest", get(handlers::get_digest))
        .route("/api/sources/status", get(handlers::get_sources_status))
        .route("/api/jobs/{id}/action", post(handlers::post_job_action))
        .with_state(state)
        .layer(CorsLayer::permissive());

    if let Some(dir) = static_dir.filter(|p| p.is_dir()) {
        let index = dir.join("index.html");
        let service = ServeDir::new(dir).fallback(ServeFile::new(index));
        router.fallback_service(service)
    } else {
        router
    }
}

pub async fn serve(
    addr: SocketAddr,
    state: AppState,
    static_dir: Option<PathBuf>,
) -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("JobFinder API listening on http://{addr}");
    axum::serve(listener, build_router_with_static(state, static_dir)).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use domain::{
        ChannelStatus, ItArea, JobCard, LocationScope, MatchLevel, UserActionState, WorkMode,
    };
    use uuid::Uuid;

    #[tokio::test]
    async fn handlers_filter_and_update_in_memory_state() {
        let id = Uuid::new_v4();
        let card = JobCard {
            id,
            title: "Estágio Backend Python".into(),
            company: "Tray / LWSA".into(),
            location_label: "Marília-SP".into(),
            location_scope: LocationScope::MariliaRegion,
            work_mode: WorkMode::Hybrid,
            area: ItArea::Dev,
            match_level: MatchLevel::Alto,
            fit_score: 86,
            req_summary: "Python, SQL".into(),
            match_reason: "Match: Python + Marília-SP".into(),
            matched_skills: vec!["Python".into()],
            url_direct: "https://lwsa.gupy.io/jobs/1".into(),
            source_name: "Mural ASSERTI".into(),
            published_at: Utc::now(),
            is_last_24h: true,
            deadline_label: None,
            action_state: UserActionState::Inbox,
        };
        let state = AppState::in_memory(
            vec![card],
            vec![ChannelStatus {
                name: "Mural ASSERTI".into(),
                public_url: "https://asserti.org.br/category/vagas/".into(),
                last_success_at: Some(Utc::now()),
            }],
        );

        let _router = build_router(state.clone());

        let axum::Json(feed) = handlers::get_jobs(
            axum::extract::State(state.clone()),
            axum::extract::Query(handlers::JobsQuery {
                window: Some("24h".into()),
                scope: Some("marilia_region".into()),
                level: Some("ALTO".into()),
                area: None,
                q: None,
            }),
        )
        .await
        .expect("feed must succeed");

        assert_eq!(feed.jobs.len(), 1);
        assert!(feed.empty_24h_message.is_none());

        let status = handlers::post_job_action(
            axum::extract::State(state.clone()),
            axum::extract::Path(id),
            axum::Json(handlers::ActionPayload {
                state: UserActionState::Dismissed,
                dismiss_reason: Some("test".into()),
            }),
        )
        .await
        .expect("action must succeed");
        assert_eq!(status, axum::http::StatusCode::NO_CONTENT);

        let axum::Json(after) = handlers::get_jobs(
            axum::extract::State(state),
            axum::extract::Query(handlers::JobsQuery {
                window: Some("24h".into()),
                scope: None,
                level: None,
                area: None,
                q: None,
            }),
        )
        .await
        .expect("feed after dismiss must succeed");
        assert!(after.jobs.is_empty());
        assert_eq!(
            after.empty_24h_message,
            Some("Sem novidades relevantes nas últimas 24h")
        );
    }
}
