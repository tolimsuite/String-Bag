# Release Rules

These rules apply when changing versions, tags, build artifacts, or release metadata.

## Versioning

- Package versions are declared in `crates/hive/Cargo.toml`, `crates/connectx/Cargo.toml`, `vendor/queen/Cargo.toml`, and `core/Cargo.toml`. Keep them aligned when releasing.
- Do not hardcode version strings outside package manifests unless they are exposed at runtime through the package metadata.

## Release Workflow

- The repository currently defines no automated release workflow or container publishing pipeline.
- Never create or push tags, publish packages, or publish binaries unless the user explicitly asks.
- When a release process is introduced, record it in `AGENTS.md` and update this rule before use.

## Build Artifacts

- Do not commit build output (`target/`, `dist/`, `node_modules/`) or generated lockfile noise outside the intended package manifests.
- Frontend and backend artifacts are built separately; backend/core commits must not include frontend build output.

## Review

- Confirm version alignment, no unintended tag/publish actions, and no generated artifacts in the change.
