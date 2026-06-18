# RustMyAdmin CMS Backend

This is the WordPress-style backend layer for YOUR website, built to stay small and fast.

## Design goals

- Remote editing Tools.
- WordPress-like pages/settings workflow without WordPress bloat.
- File-backed JSON content so the public site can remain mostly static and fast.
- Draft/live publishing instead of direct live edits.
- Atomic writes to avoid half-written JSON if the server crashes.
- Owner/editor/viewer roles.
- Owner-only database tools.

## Roles

- `owner`: full access, including database tools.
- `editor`: can edit and publish website content.
- `viewer`: can view the backend but cannot change content.

## Routes

- `/admin` — WordPress-style backend home.
- `/site/pages` — page list.
- `/site/pages/new` — create a new page draft.
- `/site/pages/:id/edit` — edit page fields.
- `/site/settings` — edit title, tagline, and nav.
- `/site/publish` — publish draft JSON to the live content JSON.
- `/site` — website/product dashboard.
- `/` — owner-only database administration.

## Content format

The backend writes `site.draft.json` and publishes to `site.json`.

Public pages can be rendered by your existing frontend by fetching `/content/site.json`, or by a future Rust static renderer.

## Why this is not bloated

No heavy CMS framework is included. The backend uses Axum, `sqlx`, sessions, Argon2, and JSON. The public website can remain static HTML/CSS/JS with one small JSON content fetch, which is far lighter than loading WordPress, PHP, plugins, themes, and a database query stack for every visitor.
