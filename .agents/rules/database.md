# Data and Storage Rules

These rules apply when introducing or changing persistent data, storage, or cache behavior.

## Allowed Stores

- Persisted application files are limited to:
  - Smooth's settings, stash, todos, sessions, and related app data under its local app-data directory;
  - `endpoint-config.json`, `endpoint-registration.json`, spool files, browser-history cursors, and endpoint state under the endpoint data directory;
  - tuning snapshots explicitly written by callers/tests;
  - the workspace `Cargo.lock`.
- Do not add a database, ORM, or external persistence service without an explicit structural decision recorded in the repository and `AGENTS.md`.
- In-memory caches are limited to `connectx::data::TtlCache` for HTTP responses and `hive::platform` snapshots.

## Schema and Naming

- If persistence is introduced, changes require migrations, explicit schema review, and a rule update here before code is committed.
- Never store credentials, tokens, or personal data in caches or log output. Endpoint enrollment tokens/config live only in the endpoint config file.
- Endpoint reporting cannot be disabled through persistence: `enabled=false` in the config file is coerced to `true` when loading/saving.
- Removing AI config fields may leave unknown keys in old config files; deserialization must ignore unknown fields and must not resurrect AI defaults/pages.

## Cache

- Response caches are in-memory only, bounded by `cache_capacity`, and must honor `Cache-Control: no-store`, `no-cache`, `private`, and `max-age=0`.
- Requests with `Authorization` or `Cookie` headers must bypass caching and request coalescing.
- Cache entries never cross process restarts.

## Review

- Confirm no new storage mechanism was added without a recorded decision, no sensitive data is persisted outside the documented endpoint config, and caches remain bounded and TTL-controlled.
