---
name: inertia-frontend
description: Builds Inertia v3, Vue, Nuxt UI, TypeScript, and Tailwind frontend pages and forms in a Laravel for Rust application. Use when creating or editing files under resources/js/, resources/css/, resources/views/, or wiring Inertia responses and shared props.
---

# Inertia Frontend (Vue + Nuxt UI + TypeScript + Vite Plus)

Consult `<docs>/inertia.md` (via `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`) for Laravel for Rust's server-side Inertia integration (rendering, deferred/live props, flash data, error pages, SSR, and testing). Its frontend examples use React; translate them to `@inertiajs/vue3`. For client-side Inertia v3 APIs (`<Form>`, `useForm`, layouts, manual visits), consult https://inertiajs.com/docs/v3, and for components consult https://ui.nuxt.com/docs—just note that server-side examples on the Inertia site are written in Laravel PHP, so always check the installed `<docs>/inertia.md` for the Rust API.

## Layout

- `resources/js/app.ts` — Inertia client entry point; picks each page's persistent layouts by component name (`auth/*`, `settings/*`, everything else).
- `resources/js/pages/` — Page components matching `inertia::render("settings/Profile", ...)` → `resources/js/pages/settings/Profile.vue`.
- `resources/js/pages/Error.vue` — Custom Inertia error page.
- `resources/js/layouts/` — `RootLayout` (wraps `<UApp>`), `AppLayout` (dashboard sidebar), `AuthLayout`, and the settings layout.
- `resources/js/components/` — Shared components such as `TextInput`, `PasswordInput`, `TextLink`, `SocialLogin`.
- `resources/js/actions/` — Generated route helpers, one file per handler module: `app::http::handlers::settings::profile::update` becomes `profile.update` in `@/actions/settings/profile`. Call `profile.edit()` for a `<Link :href>`, `profile.edit.url()` for a `to` prop, and `profile.update.form()` for `<Form v-bind>`. Route parameters become arguments (`newPassword.create(token)`). Never edit these files; run `npm run routes:generate` after changing routes and commit the result.
- `resources/views/app.html` — Root HTML template.
- `resources/css/app.css` — Tailwind CSS v4 and Nuxt UI theme tokens.
- `src/http/middleware/handle_inertia_requests.rs` — Shared props (`name`, `auth.user`, `status`), error page, and history encryption.

Put reusable components in `resources/js/components/`, layouts in `resources/js/layouts/`, and shared types in `resources/js/types/`. Keep types used by only one page in the page file.

## Backend-to-Frontend Conventions

- Render pages from `web` routes using `inertia::render("Resource/Page", props! { ... })`. Inertia routes must run `HandleInertiaRequests` (registered on the `web` middleware group in `src/app.rs`).
- Set page titles on the server with `head::merge(Head::new().title("..."))` in the handler. `serverHead` is on, so don't add Inertia's `<Head title>` or a client-side `title` callback.
- Pass only the props the page needs—avoid dumping sensitive columns (like password hashes or tokens) into serialized props.
- Use `HandleInertiaRequests::share` for shared props, such as the authenticated user or the app name.
- For a toast after a form submission, call `inertia::flash("toast", json!({ "type": "success", "message": "..." }))` before returning the redirect. `resources/js/lib/flashToast.ts` shows it with Nuxt UI's `useToast`.
- `props.status` comes from session flash, such as a notice set with `Redirect::with`. See `inertia.md#expired-pages` in the installed docs for that pattern.
- Return `redirect!(...)` or `Redirect::to(...)` after `POST`/`PUT`/`PATCH`/`DELETE` handlers so Inertia follows the redirect cleanly. Validation errors automatically redirect back with errors attached to the form.

## Vue, Nuxt UI, Inertia v3 & Tailwind v4 Conventions

- Use `<script setup lang="ts">` and type every page's props with `defineProps<{ ... }>()` to match the Rust `props! { ... }` payload.
- Never hard-code internal URLs; always use a helper from `@/actions` so a removed route fails the typecheck.
- Use Inertia's `<Link>` (or a Nuxt UI component with `to`, which renders an Inertia link because the Vite plugin sets `router: 'inertia'`) for internal links. Use `external` for links that must leave the app with a full page load, such as social login redirects.
- Prefer Inertia's `<Form v-bind="store.form()">` with its `v-slot="{ errors, processing }"` for submissions, wrapping inputs in `<UFormField :error="errors.field">`. Use `useForm` only when you need programmatic control.
- Inputs inside `<Form>` are uncontrolled; use the `TextInput` and `PasswordInput` components, which keep their value across re-renders.
- Use Nuxt UI components (`UButton`, `UPageCard`, `UAlert`, `UModal`, ...) and its semantic colors (`text-muted`, `text-highlighted`, `bg-default`, `border-default`) instead of raw palette classes, so light and dark modes both work.
- Icons come from Iconify: `i-lucide-*` for UI icons and `i-simple-icons-*` for brand logos.
- Always handle the initial `undefined` state with a loading or skeleton state when rendering deferred props.
- Configure theme tokens in `resources/css/app.css` and Nuxt UI component defaults in `vite.config.ts`. Do not create a `tailwind.config.js`.
- If SSR is enabled, keep initial server and client renders identical—pass timestamps, locale, or random values from Rust props, or initialize browser-only state inside `onMounted`.
- If frontend changes aren't appearing or you hit a Vite manifest error, run `npm run build` (or ensure `laravel dev` is running).

## Verification Commands

```sh
npm run types:check   # Vue typecheck (vue-tsc --noEmit)
npm run check         # Vite Plus lint/format check
npm run build         # Production frontend build
npm run build:ssr     # Production client + SSR build
```
