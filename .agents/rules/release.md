# Release Rules

These rules apply when changing versions, tags, build artifacts, or release metadata.

## Versioning

- The root `Cargo.toml` `[workspace.package].version` is the version source for the Smooth-derived crates (`smooth-*`). Package manifests in `crates/hive`, `crates/connectx`, `crates/endpoint`, and `crates/engine` declare their own versions; keep them aligned when releasing.
- Do not hardcode version strings outside package manifests unless exposed at runtime via package metadata.

## Release Workflow

- The repository currently defines no automated release workflow or container publishing pipeline.
- Never create or push tags, publish packages, or publish binaries unless the user explicitly asks.
- When a release process is introduced, record it in `AGENTS.md` and update this rule before use.

## Build Artifacts

- Do not commit build output (`target/`) or generated lockfile noise outside the root `Cargo.lock`.
- The Windows native shell binary `string-bag-smooth` is built from `crates/shell`. There is no web frontend artifact.

## Review

- Confirm version alignment, no unintended tag/publish actions, and no generated artifacts in the change.
