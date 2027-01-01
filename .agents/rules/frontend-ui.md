# Shell UI Rules

These rules apply when changing the native Windows shell UI in `crates/shell` and its rendering/theme crates (`compose`, `motion`, `shapes`, `core`, `platform`).

## Stack

- The UI is the Smooth-derived native Windows 10/11 shell using Direct2D/DirectComposition/DirectWrite via the pinned `windows` crate. Do not replace or redesign it with another UI toolkit or rewrite its animations/interactions. No webview, HTML/CSS/JS, Electron, Wry, WebView2, or Node/Bun toolchain may be reintroduced.
- Preserve Smooth's floating glass bar of islands, panels, Start menu, quick settings, notifications, clipboard stash, tray, and settings pages, except the removed AI features and reporting UI. Keep Windows 10 and Windows 11 both fully supported without feature cuts or downgrade copy. The only intended visual change from Smooth is replacing the AI quota island with the network optimization island/panel.
- Do not add settings/monitoring/reporting pages for endpoint reporting. Reporting is always on and has no UI.

## AI and Network Boost

- AI features must stay removed: no `Island::Ai`, `Page::Ai`, AI limits widget, AI accounts/plans, agents sessions, Claude/Codex/Copilot/OpenCode/Orca/T3 Code integration, AI search entries, AI alerts, or AI install hooks.
- The former AI slot is replaced by the network performance optimization visual (Boost island, same bar/panel layout language as Smooth) driven by real engine telemetry from `engine::BoostMonitor`: throughput, RTT, optimization cycles, health, pending-authorization hint, benchmark speedup. Preserve Smooth source, interactions and animations for everything else.
- Use Smooth's compositor primitives (charts, waves, rings) and real data; no static stock images or fake mock values. Keep animation smooth and respect Smooth's reduced-motion/saving modes.
- Labels/copy must not contain AI or reporting-control terminology. Chinese and English translations must follow the existing Smooth i18n resources.

## Source Layout

- `crates/shell/src/views/` hosts views (`bar.rs`, `widgets.rs`, `settings.rs`, `home.rs`, etc.); `state.rs` holds shell state; `app.rs` the loop; `main.rs` CLI/startup. Engine integration lives in a dedicated shell module (boost/agent bridge) rather than scattered in view functions.
- `crates/core` remains OS-free logic; `crates/platform` owns Windows API calls; `crates/compose` owns Direct2D painting; `crates/motion`/`shapes` stay reusable.
- Keep platform FFI isolated in `crates/platform`; avoid adding Windows API calls to `core` or engine crates.

## Visual and Motion

- Preserve Smooth's glass surfaces, palette, spacing, typography, accessibility, keyboard navigation, RTL support, reduced-motion, battery-saving, and contrast-theme behavior.
- New Boost visuals should feel native to Smooth: same glass card/rim/shadow language, restrained accent colors, readable numbers, compact bar footprint, detailed live panel.
- Do not regress Smooth's taskbar guard/restore or AppBar integration; QA must test `--try` without touching the host taskbar.

## Verification

- Run `cargo check -p smooth-shell --target x86_64-pc-windows-msvc` (plus `smooth-platform`/`smooth-compose` when changed), host tests for `smooth-core`/`smooth-motion`/`smooth-shapes`, and the full `bash scripts/verify-all.sh` before completion. Real UI smoke testing requires a native Windows 11 machine.
- Never launch default taskbar-replacing mode in automated tests.

## Review

- Confirm no AI feature or AI page returned, no reporting view/disable control exists, the Boost island uses live engine data, no web/legacy-shell assets were reintroduced, and taskbar restoration remains intact.
