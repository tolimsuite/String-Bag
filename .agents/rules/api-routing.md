# API and Routing Rules

These rules apply when changing public interfaces, Tauri actions, vendor ABI, or URL handling.

## Rust and Crate Interfaces

- `crates/hive` and `crates/connectx` public APIs are the library contracts. Keep existing public items backward compatible unless the task explicitly changes them; update README examples and callers in the same change.
- Vendor C ABI is declared in `vendor/nest/src/nest.h` and `vendor/trochilus/src/trochilus.h`. Keep declarations in `crates/hive/src/vendor/*.rs` aligned with the headers exactly.
- `vendor/queen` re-exports its modules from `src/lib.rs`; keep module visibility and re-exports aligned with the bridge in `crates/hive/src/vendor/queen.rs` and `crates/connectx/src/vendor.rs`.

## Tauri Actions

- Tauri actions live in `core/src/actions/<feature>.rs`, are re-exported from `core/src/actions/mod.rs`, and are registered in `core/src/lib.rs` with `invoke_handler`.
- Any new action must be registered and covered by a unit test.
- Action names use lower snake case and describe the user operation; action parameters and results use serializable structs from `serde` where structured data is returned.
- Action errors return `Result<T, String>` and only the action layer converts typed crate errors to strings.

## URLs and Network Targets

- HTTP URL parsing and validation live in `connectx::http::HttpUrl`; do not duplicate URL parsing in actions or vendor code.
- The project only talks to loopback or user-specified targets; do not hardcode third-party online API endpoints.
- Do not modify DNS, hosts, routing, or interface configuration anywhere in the codebase.

## Enforcement

- Update this rule file and `AGENTS.md` when introducing a new public boundary or package.
