# Repository Instructions

## Scope

These instructions apply to the entire repository.

## Project

- String-Bag is a cross-platform local network acceleration and endpoint security/monitoring desktop agent implemented in C, C++, and Rust. It must not call third-party online APIs, must not send monitoring data anywhere except the user-configured Insight server, and must not change DNS, hosts, routes, firewall, or network interface configuration.
- The Rust network kernel lives in `crates/hive`, the connection engine lives in `crates/connectx`, and the endpoint monitoring agent lives in `crates/endpoint`. The Tauri backend lives in `core/`. Vendored language cores live in `vendor/` and are shared by both crates.
- The web frontend uses React 19, Umi Max 4, Ant Design 6, and Ant Design Pro Components. Frontend files (`src/`, `public/`, `config/`, `package.json`, `bun.lock`, `tsconfig.json`) are excluded from backend and core commits unless the task explicitly includes frontend work.
- Structural decisions are recorded in this file and the rules under `.agents/rules/`. Keep instructions and rules aligned with the code.

## Architecture

### crates/hive

- `src/algorithm/`: self-developed algorithms — `Hive-RTT` (`rtt.rs`), `Hive-BW` (`bandwidth.rs`), `HiveCC` (`cc.rs`), and the DRR fair queue (`fair_queue.rs`).
- `src/memory/`: reusable buffer pool. `src/telemetry/`: counters, histograms, latency summaries. `src/qos/`: token-bucket pacers, priority queue, adaptive pacer.
- `src/transport/socket.rs`: TCP socket options and inspection. `src/transport/kcp.rs`: safe `KcpSession` over the C KCP core in `vendor/nest`.
- `src/platform/`: TCP tuning, snapshots, profiles, and restore for macOS, Linux, and Windows. Only documented TCP parameters may be modified, and changes must be snapshot-first and restorable.
- `src/diagnostics/`: loopback probes, throughput baseline, and gateway lookup.
- `src/vendor/`: typed bridges to `vendor/nest`, `vendor/trochilus`, and `vendor/queen`.
- `build.rs` compiles the C sources from `vendor/nest/src` and the C++ sources from `vendor/trochilus/src` into static libraries linked by hive.

### crates/connectx

- `src/net/`: resolver, Happy Eyeballs dialer, TCP/TLS transport, and connection pool.
- `src/http/`: HTTP/1.1 client, URL parsing, message types, and wire codec.
- `src/data/`: TTL cache, singleflight coalescing, gzip/deflate compression.
- `src/algo/`: `CX-AWC` adaptive concurrency window and limiter, plus `vendor/queen` congestion controller adapters.
- `src/vendor.rs`: vendor self-check exercising nest, trochilus, and queen through hive and direct queen calls.

### crates/endpoint

- Cross-platform (macOS, Windows, Linux) background endpoint agent exposed to `core` through `EndpointRuntime`.
- `src/runtime.rs` owns lifecycle, persisted `endpoint-config.json` / `endpoint-registration.json`, status snapshots, recent events, and `check_domain_access(host, source, url)` domain-policy enforcement with blocked-event reporting. `src/worker.rs` runs registration, heartbeat, control polling, remote commands (`message`, `start_recording`, `stop_recording`), and uploads on a dedicated worker thread.
- `src/api.rs` implements the Insight agent protocol (`/agent/register`, `/agent/heartbeat`, `/agent/control`, `/agent/events`, `/agent/screenshots`, `/agent/commands/{id}/result`) with bearer device tokens; types and JSON fields match the shared contract with the Insight project.
- Collectors: `src/activity.rs` (foreground app/window plus communication and browser classification, with best-effort browser URL lookup), `src/processes.rs` (process snapshots), `src/screen.rs` (xcap JPEG recording frames with dHash), `src/dlp.rs` (clipboard sensitive-content detection/masking/blocking), `src/watchers.rs` (sensitive file and removable storage events), `src/browser_history.rs` (direct read-only ingestion of local Chromium/Firefox/Safari history databases with temp-copy, schema introspection, persisted per-database cursors in `browser-history-cursor.json`, full initial history import, deterministic SHA-256 event ids, permission reporting via `permissions.browserHistory`), and `src/connections.rs` (passive established TCP connection enumeration per process via macOS `lsof`, Linux `ss` with `/proc/net/tcp{,6}` fallback, Windows `netstat -ano`, emit-once tracker producing `system_connection` events). `src/domain.rs` normalizes and matches `blocked_domains` / `allowed_domains` rules (exact rule matches apex + subdomains, `*.rule` matches subdomains only); blocked browser-window domain hits are reported as `blocked_domain_detected` network events without intercepting browser traffic or changing system network configuration.
- `src/spool.rs` keeps events and screenshot frames durable while offline under `config_dir/spool/` with a bounded budget and quarantine for permanently rejected entries. `src/config.rs` defines `EndpointConfig` and `EndpointPolicy` matching the Insight server policy schema; `src/model.rs` defines serialized status, event, binding, and preview types.
- Capture, DLP, domain access, and network behavior are driven by `EndpointPolicy`; the effective policy is the server-assigned policy when Insight has provided one, otherwise the local config policy. Browser history and process connection collection run under `capture_enabled && internet_tracking_enabled` and wait for device registration so cursors and spooling stay consistent. Screen monitoring/live screen snapshots are intentionally not part of the agent; only screen recording frames are captured. The agent never performs system tuning or network configuration and never uses a browser extension.

### vendor packages

- Every vendor package keeps its sources directly under `vendor/<package>/src/`; do not add `upstream`, `third_party`, `crates`, `tests`, README, or license files under `vendor/`.
- `vendor/nest` (C11): KCP adapter and C core (`src/kcp`), adapted msquic modules (`src/quic`), adapted netfast modules (`src/stack`). The public C API is `src/nest.h`.
- `vendor/trochilus` (C++17): C ABI bridge (`src/trochilus.h`, `src/trochilus.cpp`), brynet headers (`src/net/brynet`), and the XTCP userspace stack (`src/stack`). All 31 C++ sources participate in the build.
- `vendor/queen` (Rust): `congestion`, `kcp`, `transport::{kcp_io, kcp2_std, kcp2_embassy}`, and compiled pure-Rust tquic/quiche modules under `src/quic`. Its `build.rs` compiles `vendor/nest/src/kcp/ikcp.c` for the kcp-io FFI.
- Vendored upstream sources under `vendor/*/src` carry no comments; comments follow `.agents/rules/comment.md`.
- Upstream code that cannot be built on the default platform (msquic OpenSSL/QuicTLS paths, netfast AF_XDP/BPF paths, full tquic/quiche stacks requiring the missing BoringSSL submodule) remains source-only under `src/` and must be documented when touched.

### core

- `core/` is the Tauri 2 backend. `core/src/lib.rs` registers `AppState` and every action in `invoke_handler`.
- `core/src/actions/` contains one module per feature (`system`, `overview`, `acceleration`, `vendor`, `tuning`, `diagnostics`, `algorithm`, `qos`, `data`, `network`, `kcp`, `transport`, `endpoint`), with `mod.rs` re-exporting all actions. Every action is covered by unit tests.
- `endpoint` actions expose `endpoint_status`, `endpoint_config`, `endpoint_save_config`, `endpoint_start`, `endpoint_stop`, `endpoint_sync_now`, and `endpoint_recent_events` over the `EndpointRuntime` held in `AppState` (`core/src/actions/endpoint.rs`). Saving config applies the autostart preference through `tauri-plugin-autostart` and starts/stops the runtime according to `enabled`. All outbound request, preconnect, DNS resolution, dialer, and diagnostics target commands in `network` / `diagnostics` first call `EndpointRuntime::check_domain_access` and return an error without network I/O (and without `ActivityLog` recording) when the domain policy blocks the target.
- The Tauri entry point runs the agent silently in the background: the main window starts hidden when `background_mode && silent_start`, lives in a tray icon with show/quit items, closing the window hides it to the tray when `background_mode` is on, and macOS reopen restores the window. A background bridge thread forwards new connectx HTTP/DNS `ActivityLog` records into the endpoint runtime as network behavior events. `AppState::new()` creates the runtime without starting it so unit tests stay side-effect free.
- `overview_snapshot` returns live process memory (RSS / footprint, with the Rust heap tracked by the global allocator in `core/src/alloc.rs`), OS network interface counters, local IP, hostname, connection-pool stats, acceleration status, and recent HTTP / DNS activity recorded by the network and diagnostics command wrappers in `core/src/state.rs`. Process memory and traffic counters are implemented for macOS (`proc_pid_rusage` / `NET_RT_IFLIST2`), Linux (`/proc/self/status` / `/proc/net/dev`), and Windows (`GetProcessMemoryInfo` / `GetIfTable2` via `windows-sys`).
- `start_acceleration` / `stop_acceleration` own the acceleration session in `AccelerationManager`: starting captures the tuning snapshot first, applies the platform's first tuning profile, runs the local loopback engine benchmark (`run_engine_benchmark_impl`, comparing fresh-connection plain requests with the connectx pooled/gzip/cache/coalescing path and exposing `BenchmarkResult` in `OptimizationStats.benchmark`), and spawns the optimizer thread. While active, the optimizer runs a continuous cycle (every 2 s by default) across `vendor` (self-check), `diagnostics` (loopback TCP probe and throughput), `algorithm` (Hive-RTT, Hive-BW, HiveCC adaptive control), `qos` (self-test), `data` (gzip compression round trip), `network` (URL parse, localhost resolve, TLS info, Happy Eyeballs dialer), `kcp` (echo demo), and `transport` (socket presets), then switches between `throughput` and `low_latency` tuning profiles when latency pressure changes. Starting/stopping is snapshot-first and restorable; when system tuning fails for lack of authorization the session stays active with `pending_authorization = true` (user-space engine acceleration still applies) and `elevate_acceleration` retries authorization without restarting; the overview power switch toggles this session, shows a first-run onboarding modal, a start confirmation, an authorization pending banner with retry, uptime counts from start, and the card shows the optimization round count plus the engine speedup badge. The optimizer never touches DNS, hosts, routes, firewalls, or interface configuration.
- On macOS, applying or restoring TCP sysctl parameters without root (shared by acceleration and the config page `apply_profile` / `restore_snapshot` commands in `core/src/actions/tuning.rs`) validates every key/value, batches the writes into one `/usr/sbin/sysctl -w …` call, requests administrator authorization through `Security.framework` (`AuthorizationExecuteWithPrivileges`) with an `osascript` (`do shell script … with administrator privileges`) fallback, retries verification of the written values, and reports a cancelled or failed authorization as a command error. Background profile switches never trigger authorization dialogs: the optimizer skips the switch and records `last_error` instead.
- Actions convert crate errors to `Result<T, String>` at the boundary; crates keep typed errors. Network tests use only loopback servers.

### src

- `src/` follows the BrainID app layout: `modules/` hosts feature modules (entry `index.tsx`, `components/`, `hooks/`, `model.ts`, `requests.ts`, `style.ts`, module-local `locales/{zh-CN,en-US}.ts`), `layouts/` holds `basic-layout.tsx`, `menu.ts`, and `style.ts`, and `components/`, `constant/`, `locales/`, `styles/`, `utils/`, `hooks/` hold app-wide shared code.
- Visible menu modules are simplified to four pages: `device-overview` (device identity/registration, employee or live-room binding, realtime status and permissions including browser history, protection stats, recent events, start/stop/sync actions, compact network acceleration card backed by the existing overview hook), `monitor` (recording state and tabbed activity/communication/process/network events showing event source, duration and remote endpoint for browser history and software connections; live screen monitoring is not shown), `security` (DLP alerts, effective policy summary including domain block/allow lists, local DLP policy editor), and `settings` (Insight server URL/enrollment token/device name, tray/background/autostart switches, capture/recording policy fields including blocked and allowed domains). Shared endpoint types, invoke wrappers, polling hooks, and locale strings live under `src/modules/device/`.
- Legacy network modules remain reachable but hidden from the menu: `overview` (network acceleration onboarding/status cards), `requests` (connections/DNS lists), `config` (tuning profiles/tunables/snapshots), `traffic` (throughput/route/pool metrics), `tools` (diagnostics/vendor/HTTP/algorithm/QoS/KCP tools).
- `src/components/` is the shared UI library (barrel `index.ts`): `SurfaceCard`, `PageHeader`, `PillTabs`, `StatTile`, `KeyValuePanel`, `EmptyState`, `AnimatedNumber` (GSAP count-up), `Reveal` (GSAP entrance), `PageTransition` (GSAP route transition used by the layout), `ContextMenu` (antd Dropdown contextMenu wrapper), `Sparkline`, `LocaleSwitch`. Animations honor `prefers-reduced-motion`.
- `src/utils/` holds shared formatting (`format.ts`), traffic series helpers (`traffic.ts`), clipboard and error helpers; `src/hooks/use-traffic-meter.ts` turns traffic counters into upload/download rate/peak/total/history series shared by overview, requests, and traffic.
- Root files: `src/app.tsx` (runtime `antd` theme config and error boundary), `src/loading.tsx`, `src/requests.ts` (Tauri command wrapper), `src/system-config.ts` (branding), and `src/typings.d.ts`.
- Routes live in `config/routes.tsx`; `config/config.ts` enables the Umi Max `antd` plugin, routes, and utoopack. Global locale messages live in `src/locales/{zh-CN,en-US}/` and are merged with module-local locale files in `src/locales/index.ts`.

## Build and Verification

- Full verification: `bash scripts/verify-all.sh`. It runs `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` for `crates/hive`, `crates/connectx`, `crates/endpoint`, `vendor/queen`, and `core`.
- Package-specific checks while iterating: `cargo test` in each package directory, `cargo fmt --check`, and `cargo clippy --all-targets -- -D warnings`.
- Windows compile check for hive when touching platform or C sources: `cargo check --target x86_64-pc-windows-msvc --all-targets` in `crates/hive`. Endpoint code relies on cross-platform crates (`xcap`, `sysinfo`, `arboard`, `notify`, `active-win-pos-rs`) and keeps OS-specific paths cfg-gated for macOS, Windows, and Linux.
- All tests must be deterministic and local; no test may call third-party online services.
- Frontend checks (`bun run typecheck`, `bun run build`) are separate from `scripts/verify-all.sh`.

## CodeGraph

- A local CodeGraph index may live in `.codegraph/`; only `.codegraph/.gitignore` is tracked and generated index files stay local and ignored. Never commit `codegraph.db`, sockets, logs, or PID files.
- When the index exists, use `codegraph_codegraph_explore` (or `codegraph explore`) before grep/find or reading files when locating or understanding code. Pass the repository path as `projectPath` when the server has no default project.
- Run `codegraph init` only when the user explicitly asks; do not create or replace the index on your own. Use `codegraph sync` as the fallback for stale indexes and never let it change tracked files.

## Comment Policy

- Source code uses the minimal comment policy in `.agents/rules/comment.md`: default to no comment, only a short single-line `//` comment above a statement when it explains a non-obvious why, and no doc comments, block comments, banners, or comments in manifests, build scripts, shell scripts, JSON, YAML, or Markdown.
- Vendored sources under `vendor/` contain no comments.

## Rule Loading

Read the rules that apply before changing files:

- `.agents/rules/codegraph.md` before exploring or indexing the repository with CodeGraph.
- `.agents/rules/code-style.md` before writing or changing source code.
- `.agents/rules/dependencies.md` before adding, replacing, or removing a dependency or third-party library.
- `.agents/rules/defensive-programming.md` before writing or changing production or test code.
- `.agents/rules/error-handling.md` before changing error handling or FFI boundaries.
- `.agents/rules/security.md` before changing TLS, FFI, system tuning, or input validation code.
- `.agents/rules/encryption.md` before changing TLS, certificate handling, or cryptographic code.
- `.agents/rules/authentication-session.md` before changing transport session state or adding identity handling.
- `.agents/rules/api-routing.md` before changing public crate APIs, Tauri actions, vendor ABI, or URL handling.
- `.agents/rules/web.md` before changing HTTP client behavior or the Tauri/frontend boundary.
- `.agents/rules/database.md` before changing caches, snapshots, or storage behavior.
- `.agents/rules/frontend-ui.md` before changing frontend UI code.
- `.agents/rules/testing.md` before adding or changing tests.
- `.agents/rules/comment.md` before adding, changing, or reviewing comments.
- `.agents/rules/logging.md` before adding or changing log statements.
- `.agents/rules/changelog.md` before changing changelog files or release notes.
- `.agents/rules/commit.md` before staging or committing.
- `.agents/rules/release.md` before changing versions or release metadata.
- `.agents/rules/pull-request.md` before drafting or creating a pull request.

Rules are mandatory. When a nested `AGENTS.md` gives more specific instructions, follow it within that directory.

## Workflow

- Inspect existing code and tests before adding abstractions or dependencies.
- Keep changes scoped; do not reformat or refactor untouched code unless the task explicitly requests a repository-wide cleanup.
- After completing a change, run `bash scripts/verify-all.sh` and report the task as done only when it passes. Skip it only when the user explicitly waives testing for that task. If verification cannot run, say so and do not report the task as complete.
- Use the `review` skill for code reviews and pre-commit quality gates.
- Use the `commit` skill only when the user explicitly asks to commit.
- Work and commit directly on the single `main` branch using the format in `.agents/rules/commit.md`; never create additional branches, and never commit frontend files together with backend or core changes unless the task explicitly includes both.
- Merge pull requests with rebase (or squash) so `main` stays linear; never create merge commits. Follow `.agents/rules/pull-request.md`.
