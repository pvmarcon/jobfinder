# Changelog

All notable changes to **JobFinder** are documented in this file.
Every release preserves backward compatibility for existing PostgreSQL data (`user_actions`, `negative_rules`, `jobs`, `sources`), declarative contracts (`contracts/*.toml`), and frontend `localStorage` preferences.

## [0.2.0] — 2026-12-31

### Changed
- **Visual Redesign (X + `orca.dev` Startup Aesthetic):**
  - Pure black `#000000` canvas with `#0E1014` rounded cards (`18px`), high-contrast solid pill CTAs (`999px`), and modern startup typography (**Plus Jakarta Sans** + **Geist Mono**).
  - X-style rounded job cards with circular company monogram avatars (`24h` green indicator) and a minimalist inline SVG action bar + solid white `Abrir` pill CTA.
  - **Desktop (`>= 1180px`):** 3-column X-style layout (sticky left filter/nav sidebar, central timeline, sticky right detail pane).
  - **Mobile (`< 1024px`):** clean timeline with rounded (`20px`) Bottom Sheet on card tap for score breakdown, skill chips, and quick actions.
- **Upgrade Continuity Preserved:** 100% backward compatible with `v0.1.0` PostgreSQL schema, `contracts/*.toml`, API `v1`, and `localStorage` preferences.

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
