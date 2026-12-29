# Error Handling Rules

These rules define how failures are represented and surfaced.

## Error Types

- `crates/hive` owns `hive::Error`; `crates/connectx` owns `connectx::Error`; `core` actions convert errors to `Result<T, String>` only at the Tauri boundary.
- Do not signal failure with a boolean, a null return, an error field in a success body, or a transport-specific message string inside library code.
- Preserve the cause when converting errors: keep `std::io::ErrorKind` in `connectx::Error::Io`, keep `hive::Error` variants, and include the failing operation or key in context messages.
- Do not collapse distinct failures into one generic error.
- Error messages may include actionable context but must never include secrets, tokens, cookies, passwords, or raw request/response bodies containing them.

## Boundaries

- Convert FFI return codes and null pointers at the Rust bridge (`hive::vendor`, `hive::transport::kcp`) into typed errors before exposing them to callers.
- Keep vendor C ABI error codes numeric and documented in the package header; map each code to a distinct error variant or message.
- Translate errors to user-facing strings only in `core/src/actions`; library crates keep typed errors.
- Never panic across an FFI boundary. Every `extern "C"` function catches C++ exceptions or validates inputs and returns an error code.

## Validation

- Validate boundary inputs once at the owning boundary (Tauri action parameters, URL parsing, KCP configuration, C ABI arguments).
- Keep domain rules out of the transport layer when the domain type can enforce them.
- Do not repeat the same validation in multiple layers.

## Review

- Confirm there is one typed error model per Rust crate and one conversion point at the Tauri boundary.
- For every added catch or fallback, confirm it translates an error or adds context; otherwise delete it.
