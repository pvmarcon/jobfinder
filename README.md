# JobFinder — Radar Mobile-First de Estágios em TI

Plataforma **deterministic-first** e **mobile-first** para descobrir, filtrar e ranquear vagas de estágio em TI publicadas nos últimos **7 dias** (priorizando as últimas **24h**) para:

1. **Remoto (Brasil)**
2. **Presencial ou Híbrido em Marília (SP) e região** (Oriente, Vera Cruz, Garça, Pompeia, Bauru)

> **Princípio-chave:** todo o fluxo principal (ingestão, limpeza de URL, deduplicação por `xxhash`, filtro rígido de estágio/formatura ≥ 2027, scoring `ALTO | MÉDIO | BAIXO`, card compacto de 4 linhas e fallback de 24h) funciona **100% sem IA**. Enriquecimento opcional via Google Gemini Free Tier entra de forma desacoplada com fallback determinístico.

---

## Arquitetura & Stack

- **Backend (`backend/` — Rust Cargo Workspace):**
  - `crates/domain` — Modelos fortes, canonicalização de URL (remove `utm_*`/trackers), `xxhash` e formatador mobile de 4 linhas.
  - `crates/matcher` — Motor determinístico guiado por [contracts/profile.toml](contracts/profile.toml).
  - `crates/connectors` — Coletores isolados (GitHub Issues, Mural ASSERTI, Bluesky ATProto, Gupy regional Marília, ATS públicos Greenhouse/Lever/Workable e agregadores) guiados por [contracts/sources.toml](contracts/sources.toml), todos com fixtures offline em `fixtures/`.
  - `crates/storage` — Persistência idempotente em **PostgreSQL 16** (`sqlx`).
  - `crates/api` — API REST em **Axum** (`/health`, `/api/jobs`, `/api/digest`, `/api/sources/status`, `/api/jobs/{id}/action`).
  - `crates/cli` — Binário `jobfinder` (`ingest`, `digest`, `serve`).
- **Frontend (`frontend/` — Preact + TypeScript PWA):**
  - `@preact/signals`, Vite e Vanilla CSS com design tokens inspirados em **Linear / Orca / Vercel** (dark-first + light, cards de até 4 linhas no mobile, layout *master-detail* + `⌘K` + atalhos `J/K/O/S/X` no desktop, bundle < 20 kB gzip).
- **Engenharia Agent-First:**
  - [AGENTS.md](AGENTS.md), 7 skills em `.agents/skills/`, contratos declarativos em `contracts/` e gate único `make verify`.

---

## Quickstart

### 1. Subir PostgreSQL 16 (`pgvector`)
```bash
cp .env.example .env
make up
```

### 2. Rodar o gate completo de verificação (Rust + Preact)
```bash
make verify
```

### 3. Testar ponta a ponta sem banco/rede (modo fixtures)
```bash
# Digest mobile de 4 linhas no terminal
cd backend && cargo run -p cli -- digest --fixtures

# Subir API com fixtures + Frontend PWA
cd backend && cargo run -p cli -- serve --fixtures
# Em outro terminal:
make web-dev
```

### 4. Coleta real com PostgreSQL
```bash
export DATABASE_URL=postgres://jobfinder:jobfinder@localhost:5432/jobfinder
make ingest
make digest
make serve
```
