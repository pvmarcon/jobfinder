mod pipeline;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::net::SocketAddr;
use std::path::PathBuf;
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(name = "jobfinder", about = "Deterministic-first IT internship radar")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Run connectors concurrently, evaluate deterministically, and persist if DATABASE_URL is set
    Ingest {
        /// Run using recorded offline fixtures instead of live HTTP requests
        #[arg(long)]
        fixtures: bool,
    },
    /// Print mobile-first 4-line digest (or 24h fallback)
    Digest {
        /// Window in hours (default 24, or 168 for 7 days)
        #[arg(long, default_value_t = 24)]
        hours: i64,
        /// Run digest directly from offline fixtures without needing PostgreSQL
        #[arg(long)]
        fixtures: bool,
    },
    /// Start the Axum HTTP API server
    Serve {
        #[arg(long, default_value = "127.0.0.1:8080")]
        addr: SocketAddr,
        /// Seed API in-memory state from offline fixtures (useful without PostgreSQL)
        #[arg(long)]
        fixtures: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");

    match cli.command {
        Command::Ingest { fixtures } => {
            pipeline::run_ingest(&root, fixtures).await?;
        }
        Command::Digest { hours, fixtures } => {
            pipeline::run_digest(&root, hours, fixtures).await?;
        }
        Command::Serve { addr, fixtures } => {
            let state = pipeline::build_api_state(&root, fixtures).await?;
            api::serve(addr, state).await?;
        }
    }

    Ok(())
}
