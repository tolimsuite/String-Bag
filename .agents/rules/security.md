# Security Rules

These rules apply to all code and changes in the repository.

## Baseline

- String-Bag's network/endpoint code runs locally: it must not call third-party online APIs and must not modify DNS, hosts, routes, firewall, or network interface configuration. Smooth-derived optional features (weather, GitHub activity, lyrics, release check) keep their existing opt-in behavior; new third-party services are prohibited and background update checks stay off by default.
- Endpoint monitoring data is sent only to the configured Insight server. Reporting is mandatory and enabled by default: users cannot disable it, inspect its status/events, or open a reporting page. Configuration is deployment-provided (endpoint config file); never expose it in the shell UI.
- The shell replaces the Windows taskbar only through Smooth's reversible AppBar/snapshot/guard mechanism. Taskbar restoration must survive crashes/panics/kills and `--restore` must work offline. No other system files/settings may be changed outside documented tuning snapshots.
- System tuning actions modify only documented TCP parameters and must snapshot before applying and support restore. Network acceleration startup from the shell is quiet: it must never trigger administrator authorization prompts; pending authorization is shown as state only.
- Privileged operations must return clear permission errors when the process lacks rights.

## AI Removal

- AI features are prohibited in the repository: no AI limits/accounts, agent sessions (Claude/Codex/Copilot/OpenCode/Orca/T3 Code/Antigravity), AI settings pages, AI status line hooks, AI quota subprocess calls, or AI search entries. Review diffs for any reintroduction.

## Secrets

- Never commit credentials, tokens, private keys, environment files, or local configuration containing secrets.
- Runtime test certificates must be generated in memory during tests, not committed.
- Enrollment tokens and Insight configuration live only in the endpoint config file; never log them or expose them in the shell.

## Input Boundaries

- Engine action inputs, shell config/settings files, HTTP responses, URLs, persisted endpoint config, Windows API results, and C ABI arguments are untrusted input; validate lengths, bounds, and formats at the owning boundary.
- FFI calls must check null pointers and buffer capacities; never trust caller lengths without bounds checks.
- Keep memory safety in Rust and explicit bounds checks in C/C++ adapters.

## Dependencies

- Add dependencies only per `.agents/rules/dependencies.md`; prefer existing dependencies and std.
- Do not pull in dependencies that contact external services.
- Do not reintroduce legacy desktop shells/webview/JS runtimes, frontend toolchains, AI integration, or reporting UI dependencies.

## Logging and Caches

- Follow `.agents/rules/logging.md`; never log secrets, tokens, or full request/response bodies.
- Response caches are in-memory, bounded, and bypassed for `Authorization`/`Cookie` requests.

## Review

- Check for command injection, path traversal, unchecked FFI boundaries, disabled TLS verification, accidental commits of generated/secret files, any way to disable/view reporting, any AI feature/page, and any risk to taskbar restore.
