# Frontend UI Rules

These rules apply when changing frontend UI code, components, styles, motion, charts, or UI dependencies.

## Stack

- The frontend uses React 19, Umi Max 4, Ant Design 6, and Ant Design Pro Components in `src/`.
- Use existing project components, Ant Design components, and design tokens before adding new primitives or dependencies.
- Do not add a second UI library, font family, or design token system without an explicit rule change.

## Source Layout

- Pages and feature modules live under `src/pages/`; shared service wrappers live under `src/services/`.
- Keep feature modules grouped by feature; do not create catch-all `util`, `common`, or `misc` modules.
- Backend communication goes through typed wrappers in `src/services/` that call Tauri `invoke` actions.

## Styling and Theme

- Prefer Ant Design tokens and components; keep custom CSS scoped to the component or feature.
- Support light and dark themes where the project provides theme switching.
- Keep motion subtle and purposeful; respect reduced-motion preferences.

## Copy and Localization

- Keep user-visible copy consistent with the project's existing language and terminology.
- Do not import BrainID-specific packages such as `@brainid/site-ui` or `@brainid/site-i18n`; use local components and resources.

## Accessibility

- Use semantic HTML, accessible names for interactive controls, visible focus states, and keyboard support for custom widgets.
- Maintain readable contrast in both light and dark themes.

## Build and Verification

- Frontend checks run from the repository root: `bun run typecheck` and `bun run build`.
- Frontend changes are committed separately from backend and core changes unless the task explicitly includes both.

## Review

- Confirm the change uses existing design primitives, handles loading/empty/error states, and does not introduce console logging or dead components.
