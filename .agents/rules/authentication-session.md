# Authentication and Session Rules

These rules apply when changing code that touches identity, sessions, or transport session state.

## Scope

- The project currently exposes no user authentication or authorization system. Do not add login, accounts, or token handling without an explicit structural decision recorded in the repository and `AGENTS.md`.
- KCP sessions (`hive::transport::kcp::KcpSession`), connection pool entries, and HTTP connections are transport state, not security sessions.

## Transport State

- KCP session identifiers (`conv`) are not authentication credentials; never reuse them as security tokens.
- Connection pool keys are `(scheme, host, port)`; do not mix connections across hosts, ports, or schemes.
- TLS server identity is verified by rustls with built-in roots; never reuse a TLS connection across hosts.

## If Authentication Is Added

- Authentication and session handling must live in a dedicated module with one owner, typed errors, and tests for denial paths.
- Session identifiers and tokens must never be logged, cached in plaintext, or committed.
- State-changing operations require explicit validation at the boundary.

## Review

- Confirm the change does not introduce implicit trust in network-reported identities or bypass TLS verification.
