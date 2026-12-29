# HTTP and Frontend Boundary Rules

These rules apply when changing HTTP behavior or the Tauri/frontend boundary.

## Library HTTP Client

- `crates/connectx/src/http` is a client-only HTTP/1.1 implementation; do not add a server listener for production traffic.
- Request parsing and response framing stay in `http/codec.rs` and `http/url.rs`; handlers in `http/client.rs` orchestrate pooling, caching, coalescing, redirects, and decompression.
- Validate `Content-Length`, `Transfer-Encoding: chunked`, and `max_body_bytes` at the decoder boundary; malformed responses map to `Error::Protocol`.
- The default TLS configuration must verify certificates with built-in roots; never add an option that disables verification.
- Client tests use local loopback servers only; never call third-party online APIs.

## Tauri Actions

- Actions in `core/src/actions` are the only transport boundary between the frontend and the Rust crates.
- Network actions must use `AppState`'s shared `connectx::Client`; do not construct ad hoc sockets for HTTP requests.
- Return structured serializable result types; convert errors to `Result<T, String>` only in the action layer.
- Never expose secrets, system credentials, or arbitrary file paths without validation.

## Frontend

- The frontend (`src/`, `config/`, `public/`, `package.json`, `bun.lock`, `tsconfig.json`, `typings.d.ts`) is excluded from backend and core commits unless the task explicitly includes frontend changes.
- Frontend calls backend actions through `@tauri-apps/api` `invoke`; keep action names and payloads aligned with `core/src/actions`.

## Review

- Confirm boundary validation happens once, errors preserve context, and no third-party online endpoints are introduced.
