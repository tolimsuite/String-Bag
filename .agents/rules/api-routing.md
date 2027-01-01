# API and Routing Rules

These rules apply when changing public interfaces, engine actions, shell boundaries, vendor ABI, or URL handling.

## Rust and Crate Interfaces

- `crates/hive` and `crates/connectx` public APIs are the library contracts. Keep existing public items backward compatible unless the task explicitly changes them; update README examples and callers in the same change.
- `crates/core` (smooth-core) and `crates/platform` (smooth-platform) are internal shell APIs; keep configuration enums, settings keys, and serialized config backward compatible when practical.
- Vendor C ABI is declared in `vendor/nest/src/nest.h` and `vendor/trochilus/src/trochilus.h`. Keep declarations in `crates/hive/src/vendor/*.rs` aligned with the headers exactly.
- `vendor/queen` re-exports its modules from `src/lib.rs`; keep module visibility and re-exports aligned with the bridge in `crates/hive/src/vendor/queen.rs` and `crates/connectx/src/vendor.rs`.

## Engine Actions and Runtime

- Engine actions live in `crates/engine/src/actions/<feature>.rs`, are re-exported from `crates/engine/src/actions/mod.rs`, and keep their `*_impl` functions plus unit tests.
- `crates/engine` exposes the non-UI runtime used by the shell: `Engine::{open, with_state, start_reporting, start_acceleration, stop_acceleration, snapshot, acceleration, shutdown}` and `BoostMonitor` for shell telemetry.
- Action names use lower snake case and describe the operation; parameters/results use serializable structs from `serde` where structured data is returned.
- Action boundaries return `Result<T, String>` and only that boundary converts typed crate errors to strings. Library crates keep typed errors.
- Reporting is mandatory: the engine/shell must not expose public actions, methods, settings, views, or payloads that read endpoint reporting configuration/status/events or disable/stop reporting. Only internal startup/bridge code may touch the endpoint runtime.

## Shell Boundaries

- `crates/shell` talks to the engine only through boot/telemetry helpers (startup, shutdown, `BoostMonitor` snapshots). Do not call endpoint/network internals directly from view code.
- No HTTP server, IPC protocol for UI, or webview bridge may be added.

## URLs and Network Targets

- HTTP URL parsing and validation live in `connectx::http::HttpUrl`; do not duplicate URL parsing in actions or vendor code.
- The project only talks to loopback or user-specified targets (including the configured Insight server); do not hardcode third-party online API endpoints.
- Do not modify DNS, hosts, routing, or interface configuration anywhere in the codebase.

## Enforcement

- Update this rule file and `AGENTS.md` when introducing a new public boundary or package.
