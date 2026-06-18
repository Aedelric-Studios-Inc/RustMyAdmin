<<<<<<< HEAD
# RustMyAdmin

RustMyAdmin is a lean Rust/Axum backend that replaces the useful admin workflows from phpMyAdmin/WordPress without carrying over the bloat of a full PHP CMS stack.

It now has two surfaces:

1. **Owner-only database administration** inspired by phpMyAdmin.
2. **WordPress-style website backend** for editing YOUR website remotely, including a safe `editor`.

This is still a conversion path, not a magical line-for-line translation of phpMyAdmin and WordPress. The uploaded PHP apps contain thousands of PHP files. RustMyAdmin rebuilds the workflows you actually need in Rust/Axum so the resulting backend stays understandable, secure, and fast.

## Current Rust/Axum features

### Website backend

- `/admin` backend home, similar in spirit to WordPress admin.
- Page list, page creation, and page editing.
- Editable page fields: title, slug, status, hero title, hero subtitle, body Markdown, SEO title, SEO description.
- Site settings editor for title, tagline, and nav links.
- Draft/live publishing model.
- Atomic JSON writes to prevent corrupted content files.
- Owner/editor/viewer roles.
- Your Employees can be configured as `editor`, so they can modify the website without touching database tools.
- Static-site-friendly `site.json` output for your existing site to consume.

### Database/admin tools

- MySQL connection through `sqlx`.
- Tunable MySQL pool: min/max connections, timeouts, idle lifetime.
- Login screen with Argon2 password hash support.
- Session support.
- Database listing.
- Table listing with engine, estimated rows, collation, data size, and index size.
- Column/structure inspection.
- Table data browser with pagination.
- SQL runner with read-only guard enabled by default.
- Multiple-statement blocking.
- WordPress `wp_posts` reader for imported posts/pages.
- `/health` endpoint for Nginx/systemd uptime checks.
- Compression middleware.
- Security headers.
- Nginx and systemd deployment examples.
- Dark responsive admin UI.

## Why this is optimised instead of bloated

RustMyAdmin deliberately avoids cloning WordPress as a giant plugin/theme framework. The public website can remain mostly static and fast, while this backend writes small JSON content files.

Optimisation choices:

- No PHP runtime required.
- No WordPress plugin stack.
- No page-rendering database query on every public request.
- Small Axum route surface.
- Atomic JSON publishing.
- Read-only SQL by default.
- Owner-only database tools.
- Modest connection pool defaults for a laptop server, VPS, or Raspberry Pi.
- Static public content can be cached aggressively by Nginx/Cloudflare.

## Run locally

```bash
cp config/RustMyAdmin.toml.example config/RustMyAdmin.toml
cargo run --bin password_hash -- 'change-this-owner-password'
cargo run --bin password_hash -- 'change-this-editor-password'
```

Paste the generated hashes into `config/RustMyAdmin.toml`.

Then run:

```bash
cargo run
```

Open:

```text
http://127.0.0.1:8080/admin
```

## Example Employee account

```toml
[[users]]
username = "employee"
password_hash = "$argon2id$replace-with-generated-editor-hash"
role = "editor"
```

Employees can edit and publish website content, but he cannot use owner-only database routes.

## Website content flow

Configure:

```toml
site_content_path = ""
site_draft_path = ""
```

Workflow:

1. Edit pages/settings in `/admin`.
2. Changes save to `site.draft.json`.
3. Press **Publish draft to live site**.
4. RustMyAdmin atomically writes `site.json`.
5. Your public site reads `site.json` or a future Rust renderer builds static HTML from it.

## Environment variable config

```bash
export RUSTMYADMIN_BIND='127.0.0.1:8080'
export RUSTMYADMIN_DATABASE_URL='mysql://root:password@127.0.0.1:3306/your_database'
export RUSTMYADMIN_ADMIN_USERNAME='matthew'
export RUSTMYADMIN_ADMIN_PASSWORD_HASH='$argon2id$...'
export RUSTMYADMIN_READONLY_DEFAULT='true'
export RUSTMYADMIN_MAX_CONNECTIONS='8'
export RUSTMYADMIN_SITE_CONTENT_PATH=''
export RUSTMYADMIN_SITE_DRAFT_PATH=''
export RUSTMYADMIN_PRODUCTS_JSON_PATH=''
export RUSTMYADMIN_PUBLIC_SITE_URL=''
cargo run
```

## WordPress migration direction

Treat WordPress as a content source, not something to translate file-by-file. Start with:

- `wp_posts` for pages/posts/custom content.
- `wp_postmeta` for metadata.
- `wp_options` only for settings you actually need.
- media paths from attachment posts.
- users/roles only after proper permission modelling.

The included WordPress reader routes are an import/inspection step. The new CMS backend is the long-term replacement.

## Production notes

- Put RustMyAdmin behind HTTPS.
- Use VPN, Cloudflare Access, or IP allow-listing for the admin domain.
- Replace `MemoryStore` sessions with a persistent session store before serious production use.
- Set secure cookies once HTTPS is active.
- Keep `readonly_default = true` unless on a trusted private network.
- Never expose `.env`, SQL dumps, source zips, or config files from public static routes.

## Important limitation

I could not run `cargo check` in this container because Rust/Cargo is not installed here. The code has been written as a coherent Axum project, but you should run this locally on Arch with:

```bash
sudo pacman -S rustup
rustup default stable
cargo check
cargo run
```
=======
# RustMyAdmin-v1.0
RustMyAdmin is a lightweight reimagining of PhpMyAdmin with integrations of a CMS like Wordpress, and a CRM platform like Hubspot.all built entirely out of Rust
>>>>>>> 47bb042a5e5bb4f056b7a115491d564dce34c2ba
