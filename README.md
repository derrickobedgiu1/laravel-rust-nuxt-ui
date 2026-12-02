# Laravel for Rust + Vue + Nuxt UI Starter Kit

A [Laravel for Rust](https://laravel.com/rust/docs) starter kit with a Vue frontend served through [Inertia](https://inertiajs.com), built with [Nuxt UI](https://ui.nuxt.com) and a neutral, shadcn-style theme (Geist font, black and white primary, `0.5rem` radius).

It is the Rust counterpart of [laravel-nuxt-shadcn](https://github.com/derrickobedgiu1/laravel-nuxt-shadcn). The frontend is the same.

## Stack

- **Backend:** Laravel for Rust 0.1
- **Frontend:** Vue 3 (Composition API), TypeScript, Inertia 3
- **UI:** [Nuxt UI](https://ui.nuxt.com) 4 on Tailwind CSS 4, with Lucide icons through Iconify
- **Tooling:** Vite+ (`vp`) for build, lint and format, `cargo test` for feature tests, `cargo clippy` and `cargo fmt`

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

`laravel dev` starts the server, a queue worker and Vite. Then open `http://127.0.0.1:8000`.

To rename the project, change `name` in the `[package]` section of `Cargo.toml`. The library stays named `app`.

## Database

The kit uses Laravel for Rust's default, PostgreSQL. To use another database, follow the [database guide](https://laravel.com/rust/docs/database): swap the `database-postgres` feature in `Cargo.toml` for `database-mysql` or `database-sqlite`, and update `DB_CONNECTION` and `DATABASE_URL` in `.env`.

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
