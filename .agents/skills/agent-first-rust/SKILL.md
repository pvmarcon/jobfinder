---
name: agent-first-rust
description: Rust workspace conventions for JobFinder optimized for AI agent readability, compiler-checked safety, and fast verification loops. Use whenever creating or editing Rust crates under backend/.
---
# Agent-First Rust Conventions

## Workspace Structure
- `crates/domain` — Pure domain types, URL canonicalization, xxhash, 4-line formatter. Zero I/O.
- `crates/matcher` — Pure deterministic filtering & scoring driven by `contracts/profile.toml`. Zero I/O.
- `crates/connectors` — One file per source category. Trait-based, fixture-tested offline.
- `crates/storage` — PostgreSQL persistence via `sqlx` (runtime-checked or migrations-backed).
- `crates/api` — Thin `axum` HTTP handlers delegating to `domain`, `matcher`, and `storage`.
- `crates/cli` — `clap` entrypoint (`ingest`, `match`, `digest`, `serve`).

## Coding Standards
- Keep every `.rs` file focused and **under ~250 lines**.
- Use strong domain enums (`MatchLevel`, `LocationScope`, `WorkMode`, `ItArea`, `UserActionState`).
- Library crates use `thiserror`; binary/CLI uses `anyhow`.
- Never panic in library code (`unwrap()` / `expect()` forbidden outside `#[cfg(test)]`).
- Every new function in `domain` or `matcher` must have deterministic unit tests.

## Verification Gate
Always run `make verify` (which enforces `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`) before completing any Rust change.
