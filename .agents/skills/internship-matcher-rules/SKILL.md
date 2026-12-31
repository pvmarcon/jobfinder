---
name: internship-matcher-rules
description: Deterministic internship filtering, graduation year >= 2027 validation, and ALTO/MEDIO/BAIXO scoring rules for Pedro Marcon's profile. Use when modifying crates/matcher or contracts/profile.toml.
---
# Deterministic Internship Matcher Rules

## Candidate Profile (`contracts/profile.toml`)
- **Education:** ADS at UNIMAR (2026–2028) + Técnico em Eletricista de Manutenção (SENAI).
- **Stack:** Python/FastAPI, Java/Spring Boot, TypeScript/React, SQL/PostgreSQL/MySQL, Redis, RabbitMQ, Docker, Linux, Git, Grafana.
- **Certifications:** Azure AI-900, Docker Essentials.

## Hard Gatekeeper (Must Pass All)
1. **Freshness:** `published_at` within last 7 days (mark `is_last_24h = true` if <= 24h).
2. **Entry / Internship Level:** Must contain an internship/entry signal (`estágio`, `estagiário`, `intern`, `trainee`, `aprendiz ti`) AND must NOT contain excluded seniority in title (`sênior`, `pleno`, `especialista`, `tech lead`, `coordenador`, `gerente`).
3. **Graduation Year >= 2027:** Reject if text explicitly requires graduation before 2027 (e.g., `formação até 2026`, `formatura em 2025`, `conclusão prevista 2026`, `ensino superior completo` without `cursando`).
4. **Geographic Scope:** Must match `RemoteBrazil` or `MariliaRegion`.

## Transparent Scoring
- Sum matched skill weights from `contracts/profile.toml` + applicable bonuses (capped at 100).
- Map score to `MatchLevel`: `ALTO` (>= 65), `MEDIO` (35..64), `BAIXO` (< 35).
- Build compact `req_summary` (top 3–4 detected requirements) and `match_reason` (literal matched skills/location — never invent experience).
