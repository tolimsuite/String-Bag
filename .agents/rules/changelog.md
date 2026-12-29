# Changelog and Release Note Rules

These rules apply whenever changelog files or release notes are added or changed.

## Categories

Organize every released version under these categories, in this order; omit a category when it has no entries:

- `新增功能` / `New Features`
- `体验优化` / `Improvements`
- `问题修复` / `Bug Fixes`
- `其他变更` / `Chores`

- `CHANGELOG.zh.md` uses the Chinese headings above; `CHANGELOG.md` uses the English headings above. Keep both files synchronized entry by entry.
- Accumulate unreleased changes under `## [Unreleased]` at the top of both files, using the same category order and keeping both languages synchronized. Do not bump package versions when only adding unreleased entries.
- Put user-visible capabilities under New Features, usability and workflow improvements under Improvements, defect and security fixes under Bug Fixes, and tests, build, and maintenance changes under Chores.
- Do not hand-write release notes that diverge from the changelog files.
- When updating a published release, update the changelog files first and regenerate release notes from them.

## Scope

- Do not add a changelog or release workflow unless the repository has one or the task establishes one.
- Never push tags or publish releases unless the user explicitly asks and `.agents/rules/release.md` is followed.
