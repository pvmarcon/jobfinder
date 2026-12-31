-- JobFinder Initial Schema (PostgreSQL 16 + pgvector ready)
CREATE EXTENSION IF NOT EXISTS pgcrypto;
CREATE EXTENSION IF NOT EXISTS vector;

CREATE TABLE IF NOT EXISTS sources (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    slug TEXT UNIQUE NOT NULL,
    name TEXT NOT NULL,
    category TEXT NOT NULL,
    url TEXT NOT NULL,
    public_url TEXT NOT NULL,
    region_hint TEXT,
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    last_run_at TIMESTAMPTZ,
    last_success_at TIMESTAMPTZ,
    last_error TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS jobs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    source_id UUID NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
    external_id TEXT NOT NULL,
    url_direct TEXT NOT NULL,
    url_canonical TEXT NOT NULL,
    title TEXT NOT NULL,
    company TEXT NOT NULL,
    location_raw TEXT NOT NULL DEFAULT '',
    location_scope TEXT NOT NULL,       -- remote_br | marilia_region | other
    work_mode TEXT NOT NULL,            -- remote | hybrid | onsite | unknown
    area TEXT NOT NULL,                 -- dev | infra_devops | support | data_ai | other_it
    published_at TIMESTAMPTZ NOT NULL,
    deadline_at TIMESTAMPTZ,
    raw_hash TEXT NOT NULL,
    description_text TEXT NOT NULL,
    raw_payload JSONB,
    status TEXT NOT NULL DEFAULT 'ingested', -- ingested | filtered_out | matched | expired
    filter_reason TEXT,
    ingested_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (source_id, external_id)
);

CREATE INDEX IF NOT EXISTS idx_jobs_raw_hash ON jobs (raw_hash);
CREATE INDEX IF NOT EXISTS idx_jobs_published_at ON jobs (published_at DESC);
CREATE INDEX IF NOT EXISTS idx_jobs_status_scope ON jobs (status, location_scope);

CREATE TABLE IF NOT EXISTS job_matches (
    job_id UUID PRIMARY KEY REFERENCES jobs(id) ON DELETE CASCADE,
    match_level TEXT NOT NULL,          -- ALTO | MEDIO | BAIXO
    fit_score SMALLINT NOT NULL CHECK (fit_score BETWEEN 0 AND 100),
    req_summary TEXT NOT NULL,
    match_reason TEXT NOT NULL,
    matched_skills_json JSONB NOT NULL DEFAULT '[]'::jsonb,
    missing_skills_json JSONB NOT NULL DEFAULT '[]'::jsonb,
    matcher_mode TEXT NOT NULL DEFAULT 'deterministic', -- deterministic | gemini
    model_name TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_job_matches_level_score
    ON job_matches (match_level, fit_score DESC);

CREATE TABLE IF NOT EXISTS user_actions (
    job_id UUID PRIMARY KEY REFERENCES jobs(id) ON DELETE CASCADE,
    state TEXT NOT NULL DEFAULT 'inbox', -- inbox | saved | applied | dismissed
    dismiss_reason TEXT,
    notes TEXT,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS negative_rules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    rule_type TEXT NOT NULL,            -- company | keyword | source_pattern
    pattern TEXT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (rule_type, pattern)
);
