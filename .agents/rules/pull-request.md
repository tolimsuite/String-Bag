# Pull Request Rules

These rules apply when drafting or creating a pull request.

## Language

- Write the pull request title and body in English.
- Use a single-line Conventional Commit subject for the title, following `.agents/rules/commit.md`.

## Content

- Describe what changed, the affected packages (`crates/{hive,connectx,endpoint,engine,motion,shapes,compose,core,platform,shell}` or `vendor/{nest,trochilus,queen}`), verification performed, and any migration/compatibility step.
- Report only checks that were actually run, distinguishing host checks from Windows-target checks and native Windows runtime verification.
- Keep the pull request focused on one problem.
- Note that AI features stay removed, the network optimization island uses live engine telemetry, and reporting remains forced on with no UI controls.

## Merging

- Keep `main` linear. Merge with rebase, or squash when the branch carries fixups/review noise. Never merge with a merge commit.
- Do not merge the base branch into a pull request branch to update it. Rebase onto the latest `main` instead.
- Resolve conflicts on the branch, push, wait for every required check to pass, then merge.
- Delete the head branch after merge; do not leave stale local/remote branches.
- Do not repair history with a force push; keep the merge linear from the start and verify with `git log --first-parent`.
