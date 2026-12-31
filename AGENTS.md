# JobFinder — Agent-First Engineering Rules

## Product Identity
JobFinder is a **mobile-first IT internship discovery platform** for:
1. **Remote (Brazil)**
2. **Onsite or Hybrid in Marília (SP) and region** (Oriente, Vera Cruz, Garça, Pompeia, Bauru)

Window: published in the **last 7 days**, prioritizing the **last 24 hours**.

## Non-Negotiable Invariants
1. **Deterministic-First, AI-Enhanced:** Every core flow (ingestion, normalization, deduplication, internship filtering, `ALTO | MEDIO | BAIXO` scoring, 4-line mobile card generation, 24h empty-state fallback) MUST work 100% without any LLM or external AI API key. Optional Google Gemini Free Tier enrichment must always fall back cleanly to deterministic output.
2. **Strict Candidate Profile (`contracts/profile.toml`):**
   - Education: ADS at UNIMAR (2026–2028) + Técnico em Eletricista de Manutenção (SENAI).
   - Reject senior, pleno, specialist, lead, coordinator roles, and any job requiring graduation before **2027**.
3. **Safe Ingestion Only:** Never automate logins, clicks, or scraping against authenticated LinkedIn/Indeed accounts. Prefer official APIs (GitHub, Bluesky ATProto, WordPress REST, public ATS JSON), RSS/Atom, and email alerts.
4. **Mobile-First 4-Line Contract:** Every job card delivered to mobile must stay compact (max 4 visible lines):
   - `[ALTO|MÉDIO|BAIXO] Título • Empresa (Remoto / Marília-SP)`
   - `Req.: resumo curto + motivo do match`
   - `Link: URL direta limpa | Fonte | Prazo (se houver)`
   - Empty 24h state: `"Sem novidades relevantes nas últimas 24h"` + at most 2 updated channels.
5. **Clean URLs & Idempotency:** Strip `utm_*` and tracking query params. Deduplicate by `(source_id, external_id)` and normalized `raw_hash` (`xxhash`).
6. **Upgrade Continuity & Backward Compatibility:** Installing a newer version on top of an existing installation MUST NEVER break user data or config.
   - Database migrations in `migrations/` are strictly additive and forward-only (`IF NOT EXISTS`, never drop `user_actions` or `negative_rules`), applied automatically on startup via `storage::run_migrations`.
   - Contracts (`contracts/profile.toml`, `contracts/sources.toml`) and API payloads must preserve backward compatibility using `#[serde(default)]` for any new optional fields.
   - Frontend `localStorage` keys must be versioned and fail-safe on schema changes.

## Agent-First Codebase Conventions
- **File size target:** keep source files focused and under ~250 lines. Split by single responsibility.
- **Compiler as oracle:** Rust (`cargo clippy --all-targets -- -D warnings`, `cargo test`) and TypeScript (`strict: true`, `noUncheckedIndexedAccess: true`).
- **Declarative config:** edit `contracts/profile.toml` and `contracts/sources.toml` instead of hardcoding rules or URLs in source files.
- **Offline fixtures:** every connector must have unit tests backed by recorded payloads in `fixtures/`.
- **Verification gate:** run `make verify` before finishing any task. Never declare work done if `make verify` fails.

## Project Skills (`.agents/skills/`)
Load the relevant skill before working in its domain:
- `ui-ux-linear-vercel` — Design system, tokens, typography, Linear/Orca/Vercel aesthetics.
- `mobile-ux-ergonomics` — 4-line card contract, touch targets, PWA ergonomics, 24h fallback.
- `agent-first-rust` — Cargo workspace conventions, NewTypes, error handling, clippy rules.
- `job-connector-builder` — Adding/maintaining job sources, rate limits, URL cleanup, fixtures.
- `regional-marilia-radar` — Marília/SP regional companies, ASSERTI, regional city detection.
- `internship-matcher-rules` — Deterministic gatekeeper, graduation >= 2027 filter, scoring weights.
- `visual-qa-audit` — Mobile (`390x844`) and desktop (`1440x900`) visual/a11y verification.
