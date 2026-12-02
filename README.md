# Laravel for Rust + Vue + Nuxt UI Starter Kit

A [Laravel for Rust](https://laravel.com/rust/docs) starter kit with a Vue frontend served through [Inertia](https://inertiajs.com), built with [Nuxt UI](https://ui.nuxt.com) and a neutral, shadcn-style theme (Geist font, black and white primary, `0.5rem` radius).

It is the Rust counterpart of [laravel-nuxt-shadcn](https://github.com/derrickobedgiu1/laravel-nuxt-shadcn). The frontend is the same; the backend is written with Laravel for Rust's built-in authentication.

## Stack

- **Backend:** Laravel for Rust 0.1, with its built-in session auth, password resets, email verification and social login
- **Frontend:** Vue 3 (Composition API), TypeScript, Inertia 3
- **UI:** [Nuxt UI](https://ui.nuxt.com) 4 on Tailwind CSS 4, with Lucide and Simple Icons through Iconify
- **Tooling:** Vite+ (`vp`) for build, lint and format, `cargo test` for feature tests, `cargo clippy` and `cargo fmt`

## Features

- Login and logout, with "remember me" and rate limiting
- Registration
- Email verification
- Password reset
- Social login with Google, GitHub and Microsoft (buttons appear for the providers you configure)
- Settings: profile, password, appearance, delete account
- Dashboard layout with a collapsible, resizable sidebar, following the Nuxt UI dashboard template
- Light, dark and system colour modes

Two-factor authentication and passkeys from the PHP kit are not included, because Laravel for Rust doesn't provide them yet.

## Requirements

- Rust (see `rust-version` in `Cargo.toml`) and the [Laravel CLI](https://laravel.com/rust/docs/installation)
- Node.js and npm
- PostgreSQL, or MySQL, MariaDB or SQLite (see [Database](#database))

## Installation

```bash
git clone https://github.com/derrickobedgiu1/laravel-rust-nuxt-ui my-app
cd my-app
cp .env.example .env
npm install
laravel key:generate
laravel migrate
laravel dev
```

`laravel dev` starts the server, a queue worker (which sends the verification and password reset emails) and Vite. Then open `http://127.0.0.1:8000`.

To rename the project, change `name` in the `[package]` section of `Cargo.toml`. The library stays named `app`.

## Database

The kit uses Laravel for Rust's default, PostgreSQL. To use another database, follow the [database guide](https://laravel.com/rust/docs/database): swap the `database-postgres` feature in `Cargo.toml` for `database-mysql` or `database-sqlite`, and update `DB_CONNECTION` and `DATABASE_URL` in `.env`.

## Social login

Add the client ID and secret of each provider you want to `.env`:

```ini
GOOGLE_CLIENT_ID=
GOOGLE_CLIENT_SECRET=

GITHUB_CLIENT_ID=
GITHUB_CLIENT_SECRET=

MICROSOFT_CLIENT_ID=
MICROSOFT_CLIENT_SECRET=
```

The login and register pages show a button for each provider with a client ID. Register `{APP_URL}/auth/{provider}/callback` as the callback URL in each provider's console. The [social login guide](https://laravel.com/rust/docs/social-login) covers each provider's setup.

People who sign up with a provider have no password. They can set one on the security settings page, and they don't need one to delete their account.

## Routes on the frontend

Laravel's Wayfinder doesn't exist for Rust, so a small Vite plugin in `vite.config.ts` plays its part. It reads `laravel route:list --json` and writes a helper for each route handler to `resources/js/actions/`, one file per handler module:

```ts
import newPassword from '@/actions/auth/new_password';
import profile from '@/actions/settings/profile';

profile.edit(); // { url: '/settings/profile', method: 'get' }
profile.update.form(); // { action: '/settings/profile', method: 'patch' }
newPassword.create.url(token); // '/reset-password/abc123'
```

- While `laravel dev` runs, the helpers regenerate whenever you change `src/routes/` or `src/http/handlers/`.
- Run `npm run routes:generate` to regenerate them yourself.
- The helpers are committed, and CI fails if they're out of date.
- Removing a route that the frontend still uses fails `npm run types:check` and `npm run build`.

## Theming

The theme is split across two files:

- `resources/css/app.css` holds the Nuxt UI design tokens (radius, primary colour, backgrounds, text) and the font families.
- `vite.config.ts` holds Nuxt UI's `ui` options, such as the neutral colour and the `subtle` default variant for inputs.

Fonts (Geist and Geist Mono) load from Bunny Fonts in `resources/views/app.html`.

## Testing

```bash
cargo test
cargo clippy --all-targets
npm run types:check
npm run check
```

Tests run against the database in `.env`, each in an isolated copy, so the database user needs permission to create databases.
