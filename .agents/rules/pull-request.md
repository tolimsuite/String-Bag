# Pull Request Rules

These rules apply when drafting or creating a pull request.

## Language

- Write the pull request title and body in English.
- Use a single-line Conventional Commit subject for the title, following `.agents/rules/commit.md`.

## Content

- Describe what changed, the affected packages (`crates/hive`, `crates/connectx`, `vendor/nest`, `vendor/trochilus`, `vendor/queen`, `core`, or frontend), verification performed, and any migration or compatibility step.
- Report only checks that were actually run.
- Keep the pull request focused on one problem.
- Frontend changes must be separated from backend and core changes unless the task explicitly asks for both.

## Merging

- Keep the `main` branch linear. Merge with rebase, or with squash when the branch carries fixups or review noise. Never merge with a merge commit.
- Do not merge the base branch into a pull request branch to update it. Rebase the branch onto the latest `main` instead.
- Resolve conflicts on the branch, push, wait for every required check to pass, and then merge.
- Delete the head branch after the merge; do not leave stale local or remote branches.
- Do not repair history with a force push after the fact. Keep the merge linear from the start and verify the result with `git log --first-parent`.
