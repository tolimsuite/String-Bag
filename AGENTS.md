# Repository Instructions

## Scope

These instructions apply to the entire repository.

## Project

- String-Bag is a native Windows 10/11 shell and endpoint agent with a portable macOS/Linux host. Its desktop UI is a floating glass taskbar/Dock built from the copied and adapted Smooth codebase: `crates/motion`, `crates/shapes`, `crates/compose`, `crates/core`, `crates/platform`, and `crates/shell`. The non-Windows host in `crates/shell/src/portable` uses `winit` with the shared Smooth views, `crates/compose/src/soft` (tiny-skia + cosmic-text), and `crates/platform/src/soft`; it must reuse the existing views rather than introduce another UI toolkit. The wire-format Rust cores remain in `crates/hive`, `crates/connectx`, `crates/endpoint`, and `crates/engine`.
- There is no web frontend or legacy desktop/webview shell (including Electron/WebView/Bun/Node). Do not reintroduce those assets. The single UI is the native Smooth-derived Windows shell.
- The Smooth Windows shell replaces the system taskbar through its reversible AppBar/snapshot/guard/restore mechanism. It must always be possible to restore the taskbar after normal exit, crash, panic, or kill.
- The shell must not include AI features of any kind: no AI plan limits, AI accounts, agents/sessions, Claude/Codex/Copilot/OpenCode/Orca/T3 Code/Antigravity integrations, AI status-line hooks, AI settings pages, AI widgets, or AI search/start entries. The former AI island slot is replaced by a live network performance optimization visualization.
- Endpoint reporting is mandatory and enabled by default. Users cannot disable it, inspect its configuration/status/events, and there is no reporting or monitoring page in the UI. The shell only starts the engine's reporting runtime; it must never expose reporting controls or views.
- String-Bag's network and endpoint code must not call third-party online APIs and must not change DNS, hosts, routes, firewall, or network interface configuration. Monitoring data is sent only to the configured Insight server. Smooth-derived optional features (weather, GitHub activity, lyrics, release check) keep their existing opt-in behavior; do not add new third-party services or enable background update checks by default. Network tuning may modify documented TCP settings only through snapshots that restore.
- Structural decisions are recorded here and under `.agents/rules/`. Keep instructions and rules aligned with the code.

## Architecture

### crates/shell (smooth-shell, binary `string-bag-smooth`)

- Native Windows 10 and Windows 11 shell deriving from Smooth; Windows 10 and Windows 11 are first-class equal targets. Capability checks (`smooth_core::compat` / `smooth_platform::compat`) select equivalent OS implementations only: Windows 10 uses Wallpaper glass, Start layout XML parsing, direct notification database and available WinRT APIs; Windows 11 adds HostBackdrop/rounded DWM attributes/modern Start JSON. Do not disable islands/components, exit early on Windows 10, or route Windows 10 to another shell.
- Builds only on Windows; the minimum supported build is Windows 10 2004 (19041).

- Owns the Windows 10/11 message loop, views, input, state, tray, panels, glass surfaces, and rendering orchestration.
- `crates/shell/src/portable` hosts the same views on macOS/Linux with per-monitor windows, layered panel caching, `smooth-motion` transitions, single-instance locking, macOS Dock takeover/guard/restore, nonactivating overlay behavior, fullscreen auto-hide, and layered panel/composition tests. Portable code must not alter the Windows Direct2D path.
- Copied from Smooth; preserves its taskbar/bar behavior, Start, quick settings, notifications, clipboard stash, media, calendar, system meters, tray, window switching, settings, and recovery guard, except AI features and AI pages removed.
- Network performance optimization visual: the dedicated Boost/network optimization island and its panel render live telemetry from `engine::BoostMonitor` (throughput wave, RTT, optimization cycles, health, pending-authorization hint, benchmark speedup) using Smooth's existing animated wave/chart compositor primitives. The visualization is driven by real engine data; no AI labels or placeholders.
- Startup opens the engine runtime and starts forced reporting plus quiet network acceleration; shutdown stops them and restores the Windows taskbar. Reporting failures are not surfaced as a page or control; there is no reporting UI.
- Keeps Smooth's CLI commands (`--try`, `--quit`, `--restore`, `--guard`, `--install`, `--uninstall`, `--version`, etc.) and taskbar restore guard. Do not add settings/monitoring/reporting/AI pages.

### crates/core (smooth-core)

- OS-free decision logic for the shell: configuration (`config.rs`), layout, dates/time, search, parsers, colors, settings serialization, taskbar logic helpers, and data models. Fully unit-tested; no Windows API calls.
- AI modules removed: `agents`, `copilot`, `usage`, and AI config types/pages must not return. Keep remaining modules (weather/feeds, calendars, lyrics, GitHub activity, stash, tasks, start, etc.).

### crates/platform (smooth-platform)

- Windows 11 platform integration, one module per capability: windows/desktop, audio, media, notifications, network/Wi-Fi/VPN, power, clipboard, tray, apps, files, system stats, taskbar AppBar, input hooks, and tray menu.
- AI modules removed (`agents`, `copilot`, `opencode`, `ask`). Do not reintroduce AI quota queries or agent session readers.
- Every platform call must remain restore-safe; the taskbar guard/AppBar state must stay consistent with `crates/shell/src/guard.rs` and the restore paths. `crates/platform/src/soft` holds the macOS/Linux equivalents: Dock-safe optional commands, system_profiler/networksetup/scutil parsers, pmset battery, CoreGraphics input/window/fullscreen probes, MediaRemote via AppleScript/JXA workers, and degraded empty results for unavailable Windows-only services (tray, notification database, OCR, location, SQLite).

### crates/compose, crates/motion, crates/shapes

- `smooth-compose` draws glass, shadows, text, charts/waves and small moving parts on the Windows compositor (Direct2D/DirectComposition/DirectWrite); `crates/compose/src/soft` provides the matching tiny-skia/cosmic-text backend and cached shaping for macOS/Linux without changing the `painter` API or visuals.
- `smooth-motion` provides interruptible springs and motion tokens; `smooth-shapes` provides colors, wallpaper palettes and rectangles. Keep these platform-light and free of shell-specific policy.

### crates/engine

- Non-UI application runtime migrated from the legacy backend; no window/rendering dependencies. It owns `actions/` feature modules, `state::AppState` (shared `connectx::Client`, `ActivityLog`, `AccelerationManager`, `EndpointRuntime`), allocation tracking, and `runtime::Engine`.
- `Engine` API: `open`, `with_state` (tests), `start_reporting`, `start_acceleration`, `stop_acceleration`, `snapshot`, `acceleration`, `shutdown`. `start_reporting` forces endpoint fields enabled/auto_launch/silent_start/background_mode, persists them, starts the endpoint runtime, and runs a single activity bridge forwarding connectx HTTP/DNS records into endpoint events. `start_acceleration` uses the quiet backend (never pops macOS/Windows administrator authorization prompts; pending-authorization sessions stay active with stats).
- `BoostMonitor` (boost module) samples engine snapshots every ~500 ms for the shell: smoothed upload/download rates, 72-sample history, RTT, cycles, health, pending authorization, benchmark speedup, profile, and reporting/acceleration failure flags. All calculations are unit-tested.
- Engine must be `Send + Sync`; background workers must not block shutdown. Error boundaries return `Result<T, String>`.
- Actions expose `*_impl` logic and plain functions; `actions/endpoint.rs` is internal-only (activity conversions) and must not expose reporting status/config/stop/view APIs.

### crates/endpoint

- Background terminal agent: lifecycle, registration/heartbeat/control/upload worker, Insight protocol, collectors (activity, processes, screen frames, DLP, file/removable-storage watchers, browser history, passive connections), domain policy, and offline spool.
- Reporting is forced on: loading a config with `enabled=false` coerces and rewrites it to `enabled=true`; `update_config` cannot persist `enabled=false`. Tests cover load/save/restart coercion.
- No UI/exported view pages for reporting. Configuration is deployment-provided via the endpoint config file; the shell must never display or toggle it.

### crates/hive, crates/connectx, vendor packages

- `crates/hive`: self-developed network kernel (Hive-RTT, Hive-BW, HiveCC, DRR, buffer pool, telemetry, QoS, KCP transport, TCP diagnostics, snapshot/restore tuning). Only documented TCP parameters may be modified; snapshot before apply; never touch DNS/hosts/routes/firewalls/interfaces.
- `crates/connectx`: resolver, Happy Eyeballs dialer, TCP/TLS transport, connection pool, HTTP/1.1 client, TTL cache, coalescing, compression, CX-AWC adaptive concurrency window.
- `vendor/nest` (C11), `vendor/trochilus` (C++17), `vendor/queen` (Rust) keep their sources directly under `src/`; no extra README/license/test directories under `vendor/`. Hive/connectx access vendors only through their bridges. Vendored sources carry no comments.

## Build and Verification

- Host verification: `bash scripts/verify-all.sh` runs `cargo fmt --all -- --check`, host clippy and tests for the cross-platform crates (`hive`, `connectx`, `endpoint`, `engine`, `smooth-core`, `smooth-motion`, `smooth-shapes`), and Windows-target clippy/check for `smooth-shell`, `smooth-platform`, and `smooth-compose`.
- Windows target checks run from any host with the MSVC target installed: `cargo check --target x86_64-pc-windows-msvc -p smooth-shell` (and the same for `smooth-platform`, `smooth-compose` when changing them). Cross-compiling `engine`/`endpoint`/`connectx` for Windows requires the Windows SDK/C toolchain for `ring`; use a native Windows machine for the full product binary and its runtime tests.
- Safe manual check: on Windows 10/11 run `cargo run -p smooth-shell -- --try` (starts beside the system taskbar without touching it). Never use the default taskbar-replacing mode in automated tests.
- Tests must be deterministic and local; no third-party network calls. Do not modify host taskbar/tray settings in tests; cover restore/guard logic through unit tests.
- Frontend checks, Bun, Node, and web build commands no longer exist in this repository.

## CodeGraph

- A local CodeGraph index may live in `.codegraph/`; only `.codegraph/.gitignore` is tracked and generated index files stay local and ignored. Never commit `codegraph.db`, sockets, logs, or PID files.
- When the index exists, explore it before grep/find; run `codegraph init` only when explicitly asked, and use `codegraph sync` as the fallback that must not change tracked files.

## Comment Policy

- Source code follows `.agents/rules/comment.md`: default to no comment; only a short single-line `//` comment above a statement when it explains a non-obvious why; no doc comments (`///`, `//!`), block comments, banners, or comments in manifests/build scripts/shell/JSON/YAML/Markdown.
- Vendored sources under `vendor/` contain no comments.

## Rule Loading

Read the applicable rules before changing files:

- `.agents/rules/codegraph.md` before exploring/indexing with CodeGraph.
- `.agents/rules/code-style.md` before writing or changing source code.
- `.agents/rules/dependencies.md` before adding, replacing, or removing a dependency.
- `.agents/rules/defensive-programming.md` before writing or changing production or test code.
- `.agents/rules/security.md` before changing TLS, FFI, system tuning, taskbar replacement, reporting, or input validation code.
- `.agents/rules/encryption.md` before changing TLS, certificate handling, or cryptographic code.
- `.agents/rules/authentication-session.md` before changing transport session state or adding identity handling.
- `.agents/rules/api-routing.md` before changing public crate APIs, engine actions/runtime, vendor ABI, or URL handling.
- `.agents/rules/web.md` before changing HTTP client behavior or engine/shell boundaries.
- `.agents/rules/database.md` before changing caches, snapshots, endpoint persistence, or settings/config files.
- `.agents/rules/frontend-ui.md` (Dock/shell UI rules) before changing shell views, rendering, motion, settings pages, or taskbar UI.
- `.agents/rules/testing.md` before adding or changing tests.
- `.agents/rules/comment.md` before adding, changing, or reviewing comments.
- `.agents/rules/logging.md` before adding or changing log statements.
- `.agents/rules/changelog.md` before changing changelog files or release notes.
- `.agents/rules/commit.md` before staging or committing.
- `.agents/rules/release.md` before changing versions or release metadata.
- `.agents/rules/pull-request.md` before drafting or creating a pull request.

Rules are mandatory. Nested `AGENTS.md` files take precedence within their directory.

## Workflow

- Inspect existing code and tests before adding abstractions or dependencies.
- Keep changes scoped; do not reformat or refactor untouched code unless the task explicitly requests a repository-wide cleanup.
- After completing a change, run `bash scripts/verify-all.sh` and report the task done only when it passes. If the full check cannot run on the host (for example the Windows-only shell binary), say which checks ran and which require Windows and do not claim they passed.
- Use the `review` skill for code reviews and pre-commit gates.
- Use the `commit` skill only when the user explicitly asks to commit.
- Work and commit directly on `main`; never create feature branches.
- Merge pull requests with rebase (or squash) so `main` stays linear; never create merge commits.