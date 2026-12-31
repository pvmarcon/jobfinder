.PHONY: help up down logs fmt verify verify-rust verify-web ingest digest serve web-dev

help:
	@echo "JobFinder commands:"
	@echo "  make up          - Start PostgreSQL 16 (pgvector) via Docker Compose"
	@echo "  make down        - Stop Docker Compose services"
	@echo "  make fmt         - Format Rust workspace"
	@echo "  make verify      - Full Agent-First quality gate (Rust fmt/clippy/test + Preact tsc/build)"
	@echo "  make ingest      - Run connectors & deterministic matcher"
	@echo "  make digest      - Print compact mobile-first 4-line digest"
	@echo "  make serve       - Start Axum API server"
	@echo "  make web-dev     - Start Preact Vite dev server"

up:
	docker compose up -d

down:
	docker compose down

logs:
	docker compose logs -f postgres

fmt:
	cd backend && cargo fmt --all

verify: verify-rust verify-web
	@echo "All Agent-First verification gates passed!"

verify-rust:
	cd backend && cargo fmt --all -- --check
	cd backend && cargo clippy --workspace --all-targets -- -D warnings
	cd backend && cargo test --workspace

verify-web:
	cd frontend && npm run typecheck
	cd frontend && npm run build

ingest:
	cd backend && cargo run -p cli -- ingest

digest:
	cd backend && cargo run -p cli -- digest

serve:
	cd backend && cargo run -p cli -- serve

web-dev:
	cd frontend && npm run dev
