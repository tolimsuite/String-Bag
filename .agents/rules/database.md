# Data and Storage Rules

These rules apply when introducing or changing persistent data, storage, or cache behavior.

## Allowed Stores

- The project currently has no database. Do not add a database, ORM, or external persistence service without an explicit structural decision recorded in the repository and `AGENTS.md`.
- In-memory caches are limited to `connectx::data::TtlCache` for HTTP responses and `hive::platform` snapshots saved explicitly by the user.
- Tuning snapshots are JSON files written only when the user invokes the snapshot save action; validate the target path and report I/O errors.

## Schema and Naming

- If persistence is introduced, changes require migrations, explicit schema review, and a rule update here before code is committed.
- Never store credentials, tokens, or personal data in caches or log output.

## Cache

- Response caches are in-memory only, bounded by `cache_capacity`, and must honor `Cache-Control: no-store`, `no-cache`, `private`, and `max-age=0`.
- Requests with `Authorization` or `Cookie` headers must bypass caching and request coalescing.
- Cache entries never cross process restarts.

## Review

- Confirm no new storage mechanism was added without a recorded decision, no sensitive data is persisted, and caches remain bounded and TTL-controlled.
