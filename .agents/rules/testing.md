# Testing Rules

These rules apply to all test changes.

## Required Coverage

- Add or update tests for every behavior change. A bug fix must include a regression test demonstrating the failure.
- Do not weaken, delete, or skip a test merely to make a build pass.
- Treat smoke tests and wiring checks as wiring checks, not as coverage for application behavior.
- Cover failure paths of boundaries: invalid input, missing resources, conflicts, permission denials, and reporting-disable attempts.
- AI removal must not leave orphaned tests; remove AI-only tests with their features and keep coverage for the remaining behavior.

## Test Design

- Mirror the production module structure in the test tree and name test files after the unit under test.
- Name tests after the behavior and condition, not after the implementation.
- Prefer a plain unit test when the unit can be isolated. Use integration tests when the subject is wiring, protocol behavior, or FFI boundaries.
- Use the project's established test framework and assertion style; keep one style across each package.
- Keep tests deterministic and independent. Do not depend on execution order, wall-clock time, shared mutable files, or a live external network.
- Network tests use loopback (`127.0.0.1`) or in-memory transport only; never call third-party online APIs.
- Do not use sleep-based waiting when an observable condition can be polled; use bounded timeouts for the few timing-sensitive cases.
- Tests must not weaken security controls.
- Do not run tests that replace the real Windows taskbar or change host system settings; isolate taskbar/guard/settings logic with pure unit tests or temporary files.
- Tests that exercise the macOS-only environment (legacy tuning code) must stay cfg-gated; the shell targets Windows 11.

## Assertions

- Assert observable behavior instead of private implementation details.
- Test one logical behavior per test; multiple assertions are allowed when they describe that behavior.
- Assert the specific value or error. Do not use a bare not-null assertion as the only outcome check.

## Verification

- The full repository verification command is `bash scripts/verify-all.sh`; it runs `cargo fmt --all -- --check`, host clippy/tests for the cross-platform crates (`hive`, `connectx`, `endpoint`, `engine`, `smooth-core`, `smooth-motion`, `smooth-shapes`), and Windows-target clippy/check for `smooth-shell`, `smooth-platform`, and `smooth-compose`.
- A focused subset is useful during development but does not replace the full suite.
- Report any test/check that could not run and why (for example native Windows runtime testing). Never present an unexecuted check as passing.

## Task Completion

- Run the documented full verification command for every affected area after every completed change, before reporting the task as done.
- The verification must pass for the whole repository, not only the modules touched by the change. A task is not complete while any module fails to build or any test fails.
- Skip verification only when the user explicitly says testing is not needed for that task.
