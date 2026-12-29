# Security Rules

These rules apply to all code and changes in the repository.

## Baseline

- The project runs locally: it must not call third-party online APIs, upload telemetry, or modify DNS, hosts, routes, firewall, or network interface configuration.
- System tuning actions modify only documented TCP parameters and must snapshot before applying changes and support restore.
- Privileged operations must return clear permission errors when the process lacks rights.

## Secrets

- Never commit credentials, tokens, private keys, environment files, or local configuration containing secrets.
- Runtime test certificates must be generated in memory during tests, not committed.

## Input Boundaries

- Tauri action inputs, HTTP responses, URL strings, and C ABI arguments are untrusted input; validate lengths, bounds, and formats at the owning boundary.
- FFI calls must check null pointers and buffer capacities; never trust lengths from callers without bounds checks.
- Keep memory safety in Rust and use explicit bounds checks in vendor C/C++ adapters.

## Dependencies

- Add dependencies only per `.agents/rules/dependencies.md`; prefer existing dependencies and standard library capabilities.
- Do not pull in dependencies that contact external services.

## Logging and Caches

- Follow `.agents/rules/logging.md`; never log secrets, tokens, or full request/response bodies.
- Response caches are in-memory, bounded, and bypassed for `Authorization`/`Cookie` requests.

## Review

- Check for command injection, path traversal, unchecked FFI boundaries, disabled TLS verification, and accidental commits of generated or secret files.
