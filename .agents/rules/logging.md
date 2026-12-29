# Logging Rules

These rules apply whenever code writes a log or diagnostic message.

## Levels

- ERROR: a failure that prevented the requested outcome and needs operator attention.
- WARN: a recoverable anomaly or a degraded path that still completes.
- INFO: lifecycle events such as startup, shutdown, and explicit user actions.
- DEBUG: diagnostic detail, disabled by default, and never the only trace of a failure.
- Do not log expected control flow at WARN or ERROR.

## Format

- Use the project's logging facility when one exists; do not print to standard output or standard error from library crates (`crates/hive`, `crates/connectx`, `vendor/queen`) or vendor C/C++ code.
- Tauri actions may return structured error strings to the frontend instead of writing logs.
- Keep one declarative line per event. No banners, separators, or multi-line messages.

## Content

- Never log secrets, tokens, passwords, session identifiers, full request or response bodies, or personal data that operations do not require.
- Log a failure once, in the layer that handles it. Do not log and rethrow.
- Include what an operator needs to act: operation, target identifier, and outcome.

## Prohibited

- Standard-output/error printing (`println!`, `eprintln!`, `dbg!`) in production library code or C/C++ vendor code.
- Logging inside tight loops without sampling or aggregation.
- Logging request headers or cookies.
- Logging raw KCP or QUIC payloads.

## Verification

- Tests must not depend on printed output for assertions; assert returned values or errors.
