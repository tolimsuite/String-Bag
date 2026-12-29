# Comment Rules

These rules apply whenever a comment is added, changed, or reviewed.

## Scope

- Comments are allowed only in source code files (`.rs`, `.c`, `.h`, `.cpp`, `.hpp`).
- Never add comments to Cargo manifests, TOML, JSON, YAML, SQL, XML, build scripts, shell scripts, or Markdown files.
- Existing comments outside source code are not permission to add more; do not copy them into new files.
- This rule applies to new and changed code. Do not mass-rewrite untouched files unless the task is an explicit comment cleanup.

## Format

- Default to no comment. Add one only when the code cannot express the why by itself.
- The only permitted form is a short, single-line comment in the source language's line-comment syntax (`//`).
- Write the comment directly above the statement, field, function, or type it explains.
- Do not use block comments, doc-comment blocks (`///`, `//!`, `/** */`), consecutive comment lines, banners, separators, disabled code, or decorative runs.
- Keep one idea per comment. If the idea needs a paragraph, improve the code or move the explanation to the change description.

## Content

- Explain why the code exists, the constraint it preserves, or the failure it prevents.
- Do not restate what a clear name already says.
- Update or delete a comment when the code changes; stale comments are defects.
- Do not leave commented-out code. Delete it; version control keeps the history.
- A `TODO` or `FIXME` is allowed only when it names a tracked task and a concrete reason the work cannot be completed now.
- Do not add generated, boilerplate, or author-tag comments.
- Unsafe FFI blocks may carry one short `// SAFETY:` line directly above the `unsafe` block.

## Vendored code

- Vendored sources under `vendor/` contain no comments; do not add comments when modifying them unless a single-line safety or invariant comment is strictly required.

## Review

- When a change adds a comment, confirm it explains a non-obvious why and cannot be replaced by a clearer name or structure.
- Inspect the diff for comment additions in non-source files and remove them.
