# Dependency and Library Rules

These rules apply whenever a dependency or third-party library is added, replaced, or removed.

## Approved Selection

- The manifests in `crates/hive/Cargo.toml`, `crates/connectx/Cargo.toml`, `vendor/queen/Cargo.toml`, and `core/Cargo.toml` are the dependency source of truth for their packages.
- Use one library per concern. Do not add a second library for a capability already provided by the standard library, the platform, or an approved dependency.
- Prefer an already approved dependency even when another library is more familiar.
- Test-only dependencies follow the same approval rule. Integration tests should use the same dependency the production system uses when the test depends on that dependency's semantics.

## Vendored Sources

- Vendored C, C++, and Rust sources live under `vendor/<package>/src/` and are owned by their package; do not import their bundled JSON, HTTP, logging, or utility libraries into `crates/` or `core/` application code.
- `crates/hive` and `crates/connectx` access vendor functionality only through the bridges in `hive::vendor`, `hive::transport::kcp`, `connectx::vendor`, and `connectx::algo::vendor_cc`.
- Keep vendor package inputs in `vendor/<package>/src/`; build wiring belongs in `crates/hive/build.rs`, `vendor/queen/build.rs`, and Cargo path dependencies.

## Governance

- Do not add a library outside the approved manifests without an explicit rule change recorded in the repository.
- State the concrete need for a new dependency in the change description.
- Declare versions in the package manifest and do not duplicate them across individual module build files.
- Before adding a dependency, confirm the platform or an existing dependency does not already provide the capability, and state why the existing options are insufficient.
- Do not add third-party online services or hosted APIs as dependencies.
