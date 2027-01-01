# Dependency and Library Rules

These rules apply whenever a dependency is added, replaced, or removed.

## Approved Selection

- The manifests in `crates/{hive,connectx,endpoint,engine,motion,shapes,compose,core,platform,shell}/Cargo.toml`, `vendor/queen/Cargo.toml`, and the root `Cargo.toml` are the dependency source of truth.
- The Windows shell crates use the pinned `windows = "=0.62.2"` workspace dependency and `windows-core`/`windows-numerics` equivalents. Do not mix Windows crate versions.
- `crates/shell` may depend on `engine` for the network performance optimization telemetry and forced reporting startup. Do not add UI pages or reporting controls for it, and do not introduce a second UI toolkit.
- The non-Windows portable shell uses the existing `winit`/`softbuffer` stack and, on macOS, the existing `objc2` family (`objc2`, `objc2-core-foundation`, `objc2-core-graphics`, `objc2-foundation`, `objc2-quartz-core`). Do not replace it with iced, GPUI, or another UI toolkit; views stay in `crates/shell/src/views` and paint through `smooth-compose`.
- Do not add WebView/JavaScript runtimes (Electron, Wry, WebView2), web frontend toolchains, AI integration libraries, telemetry SDKs, or reporting UI dependencies.
- Use one library per concern. Do not add a second library for a capability already provided by the standard library, the platform, or an approved dependency.
- Prefer an already approved dependency even when another library is more familiar.
- Test-only dependencies follow the same approval rule.

## Vendored Sources

- Vendored C, C++, and Rust sources live under `vendor/<package>/src/` and are owned by their package; do not import their bundled JSON, HTTP, logging, or utility libraries into `crates/`.
- `crates/hive` and `crates/connectx` access vendor functionality only through the bridges in `hive::vendor`, `hive::transport::kcp`, `connectx::vendor`, and `connectx::algo::vendor_cc`.
- Keep vendor package inputs in `vendor/<package>/src/`; build wiring belongs in `crates/hive/build.rs`, `vendor/queen/build.rs`, and Cargo path dependencies.

## Governance

- Do not add a library outside the approved manifests without an explicit rule change recorded in the repository.
- State the concrete need for a new dependency in the change description.
- Declare versions in the package manifest and do not duplicate them across individual module build files.
- Before adding a dependency, confirm the platform or an existing dependency already provides the capability, and state why the existing options are insufficient.
- Do not add third-party online services or hosted APIs as dependencies.
