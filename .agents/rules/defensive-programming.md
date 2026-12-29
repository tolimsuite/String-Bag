# Defensive Programming Rules

These rules restrict defensive programming to system boundaries. They apply to production code, test code, and code review.

## Principle

- Validate once at the boundary and trust the value after it. Boundaries are Tauri action inputs, configuration, network payloads, files, FFI return values, and rows read from storage.
- Fail loudly. An impossible state is a defect; surface it where it is detected instead of converting it into a default value, an empty result, or a log line.
- Every guard must name the concrete input or state that reaches it. If no such input exists today, delete the guard.

## Prohibited

- Null or presence checks on values that cannot be absent: injected collaborators, objects created in the same function, and values already enforced by a constructor or type.
- Guards that only restate a required constructor or function parameter.
- Catches that log and continue, return a fallback, or rethrow the same error.
- Catching the broadest error type outside a boundary handler.
- Empty catches and ignored errors.
- Defaults that hide failure: zero or empty-string fallbacks, empty collections returned on error, unbounded retries, and best-effort branches that report nothing.
- The same validation repeated in transport, service, and persistence layers. Validate where the rule is owned; downstream layers assume it.
- Optional or nullable wrappers used only to avoid a check the type system already covers.
- Defensive copies of immutable values and of collections that are never mutated.
- Type checks and casts for types the signature already guarantees.
- Parameters, overloads, flags, and abstractions added for hypothetical callers.
- Hardening of code the task does not touch: new guards, retries, or fallbacks on unrelated paths.
- Wrapping an error without adding context.

## Required

- Validate Tauri action inputs at the action boundary, configuration at startup, and external payloads at the adapter that receives them.
- Validate C ABI inputs (`ptr == NULL`, length bounds, capacity) in the vendor C or C++ package before use; return an explicit error code instead of dereferencing invalid inputs.
- Map every FFI return code and pointer result to a typed error at the Rust boundary; never ignore a non-zero return code.
- Enforce invariants in constructors and factory functions so callers never re-check them.
- When a guard is necessary, return an error that names the violated invariant and the offending value.
- Prefer types that make illegal states unrepresentable: enums, newtypes, and required constructor parameters.
- Handle an error only in the layer that can act on it; otherwise let it propagate.
- Return an empty collection only when empty is a valid answer; never use it as an error mask.
- Do not test states the types make impossible; test boundary rejection instead.

## Review

- For every added condition, catch, presence check, default, and retry, ask which concrete input reaches it. Remove it when the answer is hypothetical.
- Report each removed guard and the failure it claimed to prevent.
