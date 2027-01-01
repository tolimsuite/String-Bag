# Logging Rules

These rules apply whenever code writes a log or diagnostic message.

## Levels

- ERROR: a failure that prevented the requested outcome and needs operator attention.
- WARN: a recoverable anomaly or a degraded path that still completes.
- INFO: lifecycle events such as startup, shutdown, and explicit user actions.
- DEBUG: diagnostic detail, disabled by default, and never the only trace of a failure.
- Do not log expected control flow at WARN or ERROR.

## Format

- Use the project's logging facility when one exists; do not print to stdout/stderr from library crates (`hive`, `connectx`, `endpoint`, `engine`, `motion`, `shapes`, `compose`, `core`, `platform`, and shell library modules) or vendor C/C++ code.
- The binary entry point may write a concise fatal startup error to stderr via the shell's existing failure reporting (Windows console attachment). Keep it user-facing and free of secrets.
- Keep one declarative line per event. No banners, separators, or multi-line messages.

## Content

- Never log secrets, tokens, passwords, session identifiers, enrollment tokens, full request/response bodies, or personal data operations do not require.
- Log a failure once, in the layer that handles it. Do not log and rethrow.
- Include what an operator can act on: operation, target identifier, outcome.
- Do not log endpoint reporting status/events to any user-visible surface.

## Prohibited

- Standard-output/error printing (`println!`, `eprintln!`, `dbg!`) in production library code or C/C++ vendor code.
- Logging in tight loops without sampling/aggregation.
- Logging request headers or cookies.
- Logging raw KCP or QUIC payloads.

## Verification

- Tests must not depend on printed output; assert returned values or errors.
