use domain::{ChannelStatus, JobCard};
use sqlx::PgPool;
use std::sync::{Arc, RwLock};

#[derive(Clone)]
pub struct AppState {
    pub pool: Option<PgPool>,
    pub memory_jobs: Arc<RwLock<Vec<JobCard>>>,
    pub memory_channels: Arc<Vec<ChannelStatus>>,
}

impl AppState {
    pub fn with_postgres(pool: PgPool) -> Self {
        Self {
            pool: Some(pool),
            memory_jobs: Arc::new(RwLock::new(Vec::new())),
            memory_channels: Arc::new(Vec::new()),
        }
    }

    pub fn in_memory(jobs: Vec<JobCard>, channels: Vec<ChannelStatus>) -> Self {
        Self {
            pool: None,
            memory_jobs: Arc::new(RwLock::new(jobs)),
            memory_channels: Arc::new(channels),
        }
    }
}
