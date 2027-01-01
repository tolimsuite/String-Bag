# Error Handling Rules

These rules define how failures are represented and surfaced.

## Error Types

- `crates/hive` owns `hive::Error`; `crates/connectx` owns `connectx::Error`; `crates/endpoint` owns `EndpointError`; `crates/engine` owns action/runtime conversion to `Result<T, String>` at its boundary.
- The Smooth-derived crates (`core`, `platform`, `compose`, `shell`) keep their established error conventions (Windows `Result`, explicit UI states, and guard restore errors). Preserve the cause and user-visible context.
- Do not signal failure with a boolean, null, an error field in a success body, or transport-specific string inside library code.
- Preserve the cause when converting errors: keep `std::io::ErrorKind` in `connectx::Error::Io`, keep `hive::Error` variants, include the failing operation/key in context messages.
- Do not collapse distinct failures into one generic error.
- Error messages may include actionable context but must never include secrets, tokens, cookies, passwords, or raw request/response bodies containing them.

## Boundaries

- Convert FFI return codes/null pointers at the Rust bridge (`hive::vendor`, `hive::transport::kcp`) into typed errors before exposing them.
- Keep vendor C ABI error codes numeric and documented in the package header; map each code to a distinct error variant/message.
- Translate errors to user-facing strings only in `crates/engine/src/actions` or the shell's presentation layer; library crates keep typed errors.
- Never panic across an FFI boundary. Every `extern "C"` function catches C++ exceptions or validates inputs and returns an error code.
- Taskbar restore/guard failures must be reported through the established shell paths; never silently continue pretending the taskbar was restored. Reporting failures must not become a UI page/control.

## Validation

- Validate boundary inputs once at the owning boundary (Engine action parameters, URL parsing, KCP configuration, C ABI arguments, persisted endpoint config, config files).
- Keep domain rules out of the transport layer when the domain type can enforce them.
- Do not repeat the same validation in multiple layers.

## Review

- Confirm there is one typed error model per Rust crate and one conversion point at each boundary.
- For every added catch/fallback, confirm it translates an error or adds context; otherwise delete it.
