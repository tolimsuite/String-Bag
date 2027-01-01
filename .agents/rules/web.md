# HTTP and Engine/Shell Boundary Rules

These rules apply when changing HTTP behavior or the Engine/Shell boundary.

## Library HTTP Client

- `crates/connectx/src/http` is a client-only HTTP/1.1 implementation; do not add a server listener for production traffic.
- Request parsing and response framing stay in `http/codec.rs` and `http/url.rs`; handlers in `http/client.rs` orchestrate pooling, caching, coalescing, redirects, and decompression.
- Validate `Content-Length`, `Transfer-Encoding: chunked`, and `max_body_bytes` at the decoder boundary; malformed responses map to `Error::Protocol`.
- The default TLS configuration must verify certificates with built-in roots; never add an option that disables verification.
- Client tests use local loopback servers only; never call third-party online APIs.

## Engine Actions

- Actions in `crates/engine/src/actions` are the boundary between runtime/shell and shared Rust crates.
- Network actions must use `AppState`'s shared `connectx::Client`; do not construct ad hoc sockets for HTTP requests.
- Return structured serializable result types; convert errors to `Result<T, String>` only in the action layer.
- Never expose secrets, credentials, arbitrary file paths, endpoint reporting status/events, or reporting disable controls.

## Shell Boundary

- `crates/shell` consumes engine telemetry and lifecycle through a dedicated boost/agent module. It must not add HTTP endpoints, in-page web content, or reporting views.
- Reporting starts unconditionally at shell startup via the engine; the shell must not display its state or offer a stop/disable control.
- Do not add AI services, AI status lines, or agent session communication.

## Review

- Confirm boundary validation happens once, errors preserve context, and no third-party online endpoints, reporting-control UI, or AI integrations are introduced.
