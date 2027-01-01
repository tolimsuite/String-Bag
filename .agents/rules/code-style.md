# Code Style Rules

These rules apply to all source code in the repository, whatever the language.

## Structure

- Organize code by feature. Do not create catch-all `util`, `common`, or `misc` modules; share code only after a second concrete use and give it a narrowly named home.
- Keep transport, protocol, application, UI, and FFI boundaries separate. `crates/hive` owns the network kernel; `crates/connectx` the connection engine; `crates/endpoint` endpoint capture/reporting; `crates/engine` non-UI application actions/runtime; `crates/{motion,shapes,compose,core,platform,shell}` the Smooth-derived Windows shell; `vendor/*` the C/C++/Rust implementations.
- Keep domain types free of UI/window/platform annotations where possible.
- Keep mutable state out of shared singletons except explicit process-wide shell/engine singletons required by the architecture.
- Do not create empty modules, packages, or directories.
- Keep vendored sources in their package's `src/` tree; do not reintroduce `upstream`, `third_party`, `crates`, or similar directories under `vendor/`.

## Naming

- Use intention-revealing names. Prefer a rename over a comment that explains a poor name.
- Use English for identifiers, comments, and commit messages across the repository.
- Name files, types, and functions after what they represent or do, not after the layer that contains them.
- Do not prefix type or file names with the project or product name. The package already carries the namespace.

## Code

- Prefer immutability. Build types that make illegal states unrepresentable.
- Keep functions small and focused on one level of abstraction.
- Prefer explicit code over clever code.
- Do not return null or an empty value to mask an error; use an explicit error or result type.
- Use the language's date and time library; store and transmit timestamps in UTC with an explicit offset or zone.
- Do not leave dead code, unused parameters, or commented-out code. Delete it; version control keeps the history.
- Catch the narrowest error type possible; never swallow errors or discard their causes.
- Do not print to standard output or standard error from library code; report failures through errors or the project's logging/UI state.
- Unsafe code is only allowed at FFI/platform boundaries and must carry a short safety justification comment as allowed by `.agents/rules/comment.md`.
- Follow `.agents/rules/comment.md` before adding any comment.

## Formatting

- Follow the formatter and linter configuration committed in the repository (`cargo fmt` with root `rustfmt.toml`, `cargo clippy`).
- When tooling does not settle a style question, match the surrounding code, especially the Smooth-derived crates.
- Do not reformat or rename unrelated code.

## Dependencies

- Add a dependency only for a concrete, present need. Do not add a second library for a capability the standard library or an existing dependency already provides.
- State why a new dependency is required in the change description.
- Manage dependency versions in one place per package manifest / workspace.
