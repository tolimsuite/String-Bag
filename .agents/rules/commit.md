# Commit Rules

These rules apply whenever an agent stages or commits changes in this repository.

## Authorization

- Commit only when the user explicitly asks.
- Never push, open a pull request, change a remote ref, amend, rebase, or otherwise rewrite history unless the user separately asks.
- Use the `commit` skill (`.agents/skills/commit/SKILL.md`) to execute the commit workflow.

## Branch Workflow

- The repository keeps only one branch: `main`. Work and commit directly on `main`; never create feature, fix, or topic branches.
- Check the current branch with `git branch --show-current` before staging; it must be `main`.
- Keep `main` linear by fast-forwarding or rebasing; never create merge commits.
- Do not rename, delete, or rewrite `main` unless the user asks.

## Commit Shape

Use a single-line Conventional Commits subject:

```text
<type>: <subject>
<type>!: <subject>
```

The `!` immediately after the type marks a breaking change. Use one of `feat`, `fix`, `refactor`, `docs`, `test`, `build`, `ci`, `perf`, `style`, or `chore`.

Examples:

```text
feat: add adaptive concurrency window limiter
fix: close stale pooled connection before retry
docs: document vendor package build inputs
```

The complete commit message must be one line that:

- uses lowercase English and imperative mood;
- is at most 72 characters;
- has no trailing period or commit scope.

Do not add a body, change list, or extra trailers.

## Change Boundaries

- One commit must contain one coherent change. Split unrelated edits into separate commits.
- Stage only intended paths and hunks. Do not use `git add -A`, `git add .`, or `git commit -am`.
- Never stage secrets, credentials, certificates, local environment files, build output, editor-generated files, lockfile noise, generated files that were not intentionally regenerated, or local CodeGraph data.
- Frontend files (`src/`, `public/`, `config/`, `package.json`, `bun.lock`, `tsconfig.json`, `typings.d.ts`, `umi-home.png`) stay out of backend and core commits unless the task explicitly includes frontend work.
- Do not use, pop, apply, drop, or modify a stash unless the user explicitly instructs it.
- Put migration or impact details in the pull request or task summary, not the commit message.

## Required Checks

Before committing:

- Confirm the staged change is coherent and belongs to the current task.
- Run the repository's documented verification command (`bash scripts/verify-all.sh`) when source, resource, or build files change. If no verification command exists yet, state that and do not pretend it ran.
- Run `git diff --check` and `git diff --cached --check`.
- Confirm `git status --short` and `git diff --cached --stat` contain only intended paths.
- Review the staged diff for secrets and unintended generated files.

If any check fails, fix the issue or stop and report it. Do not bypass hooks or commit around a failed check.
