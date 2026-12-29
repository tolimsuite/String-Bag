# Frontend UI Rules

These rules apply when changing frontend UI code, components, styles, motion, charts, or UI dependencies.

## Stack

- The frontend uses React 19, Umi Max 4, Ant Design 6, and Ant Design Pro Components in `src/`.
- Use existing project components, Ant Design components, and design tokens before adding new primitives or dependencies.
- Do not add a second UI library, font family, or design token system without an explicit rule change.

## Source Layout

- Feature modules live under `src/modules/<feature>/` with `index.tsx`, `components/`, `hooks/`, `model.ts`, `requests.ts`, and `style.ts` as described in `AGENTS.md`.
- Layout files live under `src/layouts/` (`basic-layout.tsx`, `menu.ts`, `style.ts`); app-wide shared code lives under `src/components/`, `src/constant/`, `src/locales/`, `src/styles/`, and `src/utils/`.
- Root files are `src/app.tsx`, `src/loading.tsx`, `src/requests.ts`, `src/system-config.ts`, and `src/typings.d.ts`.
- Routes live in `config/routes.tsx`; Umi Max configuration lives in `config/config.ts`.
- Backend communication goes through `src/requests.ts`, which wraps Tauri `invoke` actions.

## Styling and Theme

- Prefer Ant Design tokens and components; keep custom CSS scoped to the component or feature.
- Support light and dark themes where the project provides theme switching.
- Keep motion subtle and purposeful; respect reduced-motion preferences.

## Copy and Localization

- Keep user-visible copy consistent with the project's existing language and terminology.
- Use local components, locales, and style resources; do not add an external design system package.

## Accessibility

- Use semantic HTML, accessible names for interactive controls, visible focus states, and keyboard support for custom widgets.
- Maintain readable contrast in both light and dark themes.

## Build and Verification

- Frontend checks run from the repository root: `bun run typecheck` and `bun run build`.
- Frontend changes are committed separately from backend and core changes unless the task explicitly includes both.

## Review

- Confirm the change uses existing design primitives, handles loading/empty/error states, and does not introduce console logging or dead components.
