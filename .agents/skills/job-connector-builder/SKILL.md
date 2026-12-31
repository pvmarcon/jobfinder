---
name: job-connector-builder
description: Standard procedure for adding or updating a job source connector in JobFinder with rate limiting, clean URLs, and offline fixtures. Use when implementing or debugging job scrapers/APIs.
---
# Job Connector Builder

## Checklist for Adding a Source
1. Register the source in `contracts/sources.toml` (`slug`, `name`, `category`, `url`, `public_url`, `poll_interval_minutes`).
2. Implement the parser in `backend/crates/connectors/src/<category>.rs` implementing the `JobConnector` trait.
3. Enforce safety & politeness:
   - Never automate authenticated LinkedIn/Indeed accounts.
   - Set a clear `User-Agent` header and respect per-domain rate limits / timeouts (10s max).
   - Send `ETag` / `If-Modified-Since` when supported.
4. Normalize every item into `RawJob`:
   - Clean direct URL via `domain::url::canonicalize_url`.
   - Compute `raw_hash` via `domain::hash::normalized_hash`.
   - Preserve `published_at` accurately (discard items older than 7 days when date is known).
5. Add at least one offline payload file in `fixtures/<source_slug>/` and a unit test verifying parsing without network access.
6. Run `make verify`.
