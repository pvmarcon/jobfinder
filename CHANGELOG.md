# Changelog

All notable changes to **JobFinder** are documented in this file.
Every release preserves backward compatibility for existing PostgreSQL data (`user_actions`, `negative_rules`, `jobs`, `sources`), declarative contracts (`contracts/*.toml`), and frontend `localStorage` preferences.

## [0.1.0] — 2026-12-31

### Added
- **Deterministic-First Rust Core (`backend/`):**
  - `crates/domain`: strong domain models, URL tracking-param cleaner (`utm_*`, `fbclid`, `gclid`, `ref`), `xxhash` deduplication, compact 4-line mobile card formatter and `"Sem novidades relevantes nas últimas 24h"` fallback.
  - `crates/matcher`: declarative internship matcher driven by `contracts/profile.toml` (ADS UNIMAR 2026–2028, SENAI, stack weights, Marília-SP regional radar + Remote BR, strict rejection of senior/pleno/specialist and graduation `< 2027`).
  - `crates/connectors`: isolated connectors with offline fixtures for GitHub Issues, Mural ASSERTI (WordPress REST), Bluesky ATProto, Gupy regional companies, Greenhouse, Lever, Workable, and HTML aggregators.
  - `crates/storage`: PostgreSQL 16 repositories with automatic forward-only `sqlx` migrations on startup (`0001_initial.sql`).
  - `crates/api` & `crates/cli`: Axum REST API (`/health`, `/api/jobs`, `/api/digest`, `/api/sources/status`, `/api/jobs/{id}/action`) and `jobfinder` CLI (`ingest`, `digest`, `serve`).
- **Mobile-First Preact PWA (`frontend/`):**
  - Ultra-lightweight Preact + TypeScript + `@preact/signals` app (~15 kB gzipped JS) styled with a Linear/Orca/Vercel-inspired design system (dark-first + light theme, 4-line mobile cards, desktop master-detail, `⌘K` Command Palette, `J/K/O/S/X` keyboard shortcuts).
- **Agent-First Engineering & CI:**
  - `AGENTS.md`, 7 custom `.agents/skills/`, declarative TOML contracts, `Makefile` (`make verify`), and GitHub Actions CI.
