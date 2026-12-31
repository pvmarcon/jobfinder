mod pipeline;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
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
    /// Start the Axum HTTP API server (reads $PORT if --addr is omitted)
    Serve {
        #[arg(long)]
        addr: Option<SocketAddr>,
        /// Seed API in-memory state from offline fixtures (useful without PostgreSQL)
        #[arg(long)]
        fixtures: bool,
        /// Optional static frontend directory (defaults to ./frontend/dist if present)
        #[arg(long)]
        static_dir: Option<PathBuf>,
    },
}

fn resolve_workspace_root() -> PathBuf {
    if let Ok(cwd) = std::env::current_dir()
        && cwd.join("contracts/profile.toml").exists()
    {
        return cwd;
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn resolve_bind_addr(explicit: Option<SocketAddr>) -> SocketAddr {
    if let Some(addr) = explicit {
        return addr;
    }
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), port)
}

#[tokio::main]
async fn main() -> Result<()> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let cli = Cli::parse();
    let root = resolve_workspace_root();

    match cli.command {
        Command::Ingest { fixtures } => {
            pipeline::run_ingest(&root, fixtures).await?;
        }
        Command::Digest { hours, fixtures } => {
            pipeline::run_digest(&root, hours, fixtures).await?;
        }
        Command::Serve {
            addr,
            fixtures,
            static_dir,
        } => {
            let bind_addr = resolve_bind_addr(addr);
            let static_path = static_dir.or_else(|| {
                let candidate = root.join("frontend/dist");
                candidate.is_dir().then_some(candidate)
            });
            let state = pipeline::build_api_state(&root, fixtures).await?;
            api::serve(bind_addr, state, static_path).await?;
        }
    }

    Ok(())
}
