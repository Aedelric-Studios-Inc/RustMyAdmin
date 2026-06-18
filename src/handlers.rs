use axum::{extract::{Form, Path, Query, State}, response::{Html, IntoResponse, Redirect}, http::StatusCode, Json};
use serde::{Deserialize, Serialize};
use tower_sessions::Session;
use html_escape::encode_text;

use crate::{AppState, auth::{self, LoginForm}, ui, website};

#[derive(Debug, Deserialize)]
pub struct PageQuery { pub page: Option<u64>, pub limit: Option<u64> }

pub async fn health() -> Json<Health> { Json(Health { status: "ok" }) }

#[derive(Debug, Serialize)]
pub struct Health { status: &'static str }

pub async fn index(State(state): State<AppState>, session: Session) -> impl IntoResponse {
    let Some(user) = auth::current_user(&session).await else { return Redirect::to("/login").into_response(); };
    if !user.role.can_admin_db() { return Redirect::to("/admin").into_response(); }
    match state.db.databases().await {
        Ok(dbs) => {
            let items = dbs.into_iter().map(|d| format!(r#"<li><a href="/db/{0}">{0}</a></li>"#, encode_text(&d.name))).collect::<String>();
            Html(ui::layout("Databases - RustMyAdmin", Some(&user), format!("<section class=card><h1>Databases</h1><p class=muted>Connection pooling and read-only safeguards are enabled by default.</p><ul class=list>{}</ul></section>", items))).into_response()
        }
        Err(e) => error_page(user, e).into_response(),
    }
}

pub async fn login_page() -> Html<String> { Html(ui::login(None)) }

pub async fn login_post(State(state): State<AppState>, session: Session, Form(form): Form<LoginForm>) -> impl IntoResponse {
    if let Some(role) = state.config.verify_login(&form.username, &form.password) {
        if let Err(e) = auth::login_session(&session, &form.username, role).await {
            return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response();
        }
        Redirect::to("/").into_response()
    } else {
        Html(ui::login(Some("Invalid username or password."))).into_response()
    }
}

pub async fn logout(session: Session) -> impl IntoResponse {
    let _ = auth::logout_session(&session).await;
    Redirect::to("/login")
}

pub async fn db_tables(State(state): State<AppState>, session: Session, Path(database): Path<String>) -> impl IntoResponse {
    let Some(user) = auth::current_user(&session).await else { return Redirect::to("/login").into_response(); };
    if !user.role.can_admin_db() { return Html(ui::deny(&user, "Only owner accounts can use database administration tools.")).into_response(); }
    match state.db.tables(&database).await {
        Ok(tables) => {
            let rows = tables.into_iter().map(|t| format!(r#"<tr><td><a href="/db/{}/table/{}">{}</a></td><td><a href="/db/{}/table/{}/browse">Browse</a></td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>"#,
                encode_text(&database), encode_text(&t.name), encode_text(&t.name),
                encode_text(&database), encode_text(&t.name),
                encode_text(t.engine.as_deref().unwrap_or("")),
                t.rows.map(|r| r.to_string()).unwrap_or_default(),
                encode_text(t.collation.as_deref().unwrap_or("")),
                t.data_mb.map(|v| format!("{v:.2}")).unwrap_or_default(),
                t.index_mb.map(|v| format!("{v:.2}")).unwrap_or_default(),
            )).collect::<String>();
            let wp_links = r#"<p><a href="/wordpress/posts">WordPress posts</a> · <a href="/wordpress/pages">WordPress pages</a></p>"#;
            Html(ui::layout(&format!("{} - RustMyAdmin", database), Some(&user), format!(r#"<section class=card><h1>{}</h1><p><a href="/">← Databases</a></p>{}<table><thead><tr><th>Table</th><th>Data</th><th>Engine</th><th>Rows</th><th>Collation</th><th>Data MB</th><th>Index MB</th></tr></thead><tbody>{}</tbody></table></section>"#, encode_text(&database), wp_links, rows))).into_response()
        }
        Err(e) => error_page(user, e).into_response(),
    }
}

pub async fn table_columns(State(state): State<AppState>, session: Session, Path((database, table)): Path<(String, String)>) -> impl IntoResponse {
    let Some(user) = auth::current_user(&session).await else { return Redirect::to("/login").into_response(); };
    if !user.role.can_admin_db() { return Html(ui::deny(&user, "Only owner accounts can use database administration tools.")).into_response(); }
    match state.db.columns(&database, &table).await {
        Ok(cols) => {
            let rows = cols.into_iter().map(|c| format!("<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                encode_text(&c.name), encode_text(&c.column_type), encode_text(&c.nullable), encode_text(&c.key),
                encode_text(c.default_value.as_deref().unwrap_or("NULL")), encode_text(&c.extra))).collect::<String>();
            let sql = format!("SELECT * FROM `{}`.`{}` LIMIT {};", database.replace('`', "``"), table.replace('`', "``"), state.config.default_query_limit);
            Html(ui::layout(&format!("{}.{} - RustMyAdmin", database, table), Some(&user), format!(r#"<section class=card><h1>{}.{}</h1><p><a href="/db/{}">← Tables</a> · <a href="/db/{}/table/{}/browse">Browse data</a></p><table><thead><tr><th>Column</th><th>Type</th><th>Null</th><th>Key</th><th>Default</th><th>Extra</th></tr></thead><tbody>{}</tbody></table><h2>Query</h2><form method="post" action="/sql"><textarea name="sql">{}</textarea><button>Run SQL</button></form></section>"#, encode_text(&database), encode_text(&table), encode_text(&database), encode_text(&database), encode_text(&table), rows, encode_text(&sql)))).into_response()
        }
        Err(e) => error_page(user, e).into_response(),
    }
}

pub async fn browse_table(State(state): State<AppState>, session: Session, Path((database, table)): Path<(String, String)>, Query(q): Query<PageQuery>) -> impl IntoResponse {
    let Some(user) = auth::current_user(&session).await else { return Redirect::to("/login").into_response(); };
    if !user.role.can_admin_db() { return Html(ui::deny(&user, "Only owner accounts can use database administration tools.")).into_response(); }
    let page = q.page.unwrap_or(1).max(1);
    match state.db.browse_table(&database, &table, page, q.limit).await {
        Ok(result) => {
            let table_html = ui::result_table(&result.columns, &result.rows);
            Html(ui::layout(&format!("Browse {}.{} - RustMyAdmin", database, table), Some(&user), format!(r#"<section class=card><h1>Browse {}.{}</h1><p><a href="/db/{}/table/{}">← Structure</a></p>{}<p class=pager><a href="?page={}">Previous</a> <b>Page {}</b> <a href="?page={}">Next</a></p></section>"#, encode_text(&database), encode_text(&table), encode_text(&database), encode_text(&table), table_html, page.saturating_sub(1).max(1), page, page + 1))).into_response()
        }
        Err(e) => error_page(user, e).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub struct SqlForm { pub sql: String }

pub async fn run_sql(State(state): State<AppState>, session: Session, Form(form): Form<SqlForm>) -> impl IntoResponse {
    let Some(user) = auth::current_user(&session).await else { return Redirect::to("/login").into_response(); };
    if !user.role.can_admin_db() { return Html(ui::deny(&user, "Only owner accounts can use database administration tools.")).into_response(); }
    match state.db.run_sql(&form.sql, state.config.readonly_default).await {
        Ok(result) => {
            let table = ui::result_table(&result.columns, &result.rows);
            Html(ui::layout("SQL Result - RustMyAdmin", Some(&user), format!(r#"<section class=card><h1>SQL Result</h1><p><a href="/">← Databases</a></p><form method="post" action="/sql"><textarea name="sql">{}</textarea><button>Run SQL</button></form>{}</section>"#, encode_text(&form.sql), table))).into_response()
        }
        Err(e) => error_page(user, e).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub struct WordpressQuery { pub database: Option<String>, pub limit: Option<u64> }

pub async fn wordpress_posts(State(state): State<AppState>, session: Session, Query(q): Query<WordpressQuery>) -> impl IntoResponse {
    wordpress_listing(state, session, q.database, "post", q.limit.unwrap_or(50), "WordPress Posts").await
}

pub async fn wordpress_pages(State(state): State<AppState>, session: Session, Query(q): Query<WordpressQuery>) -> impl IntoResponse {
    wordpress_listing(state, session, q.database, "page", q.limit.unwrap_or(50), "WordPress Pages").await
}

async fn wordpress_listing(state: AppState, session: Session, database: Option<String>, kind: &str, limit: u64, title: &str) -> impl IntoResponse {
    let Some(user) = auth::current_user(&session).await else { return Redirect::to("/login").into_response(); };
    if !user.role.can_admin_db() { return Html(ui::deny(&user, "Only owner accounts can use database administration tools.")).into_response(); }
    let Some(database) = database.or_else(|| default_database_from_url(&state.config.database_url)) else {
        return Html(ui::layout(title, Some(&user), "<section class=card><h1>Missing database</h1><p>Add ?database=your_db to the URL.</p></section>".to_string())).into_response();
    };
    match state.db.wordpress_posts(&database, kind, limit).await {
        Ok(result) => Html(ui::layout(title, Some(&user), format!("<section class=card><h1>{}</h1><p>Database: <code>{}</code></p>{}</section>", title, encode_text(&database), ui::result_table(&result.columns, &result.rows)))).into_response(),
        Err(e) => error_page(user, e).into_response(),
    }
}

pub async fn site_dashboard(State(state): State<AppState>, session: Session) -> impl IntoResponse {
    let Some(user) = auth::current_user(&session).await else { return Redirect::to("/login").into_response(); };
    let mut cards = String::new();
    if state.config.site_content_path.is_some() || state.config.site_draft_path.is_some() {
        cards.push_str(&format!("<section class=card><h1>CMS Content</h1><p><a href='/site/pages'>Edit pages</a> · <a href='/site/settings'>Site settings</a></p><p class=muted>Draft: <code>{}</code><br>Live: <code>{}</code></p></section>", encode_text(state.config.site_draft_path.as_deref().unwrap_or("not set")), encode_text(state.config.site_content_path.as_deref().unwrap_or("not set"))));
    }
    if let Some(path) = &state.config.products_json_path {
        match website::load_products(path).await {
            Ok(products) => {
                let rows = products.iter().take(100).map(|p| {
                    let price = p.variants.iter().filter_map(|v| v.price_usd).fold(None, |acc: Option<(f64, f64)>, x| Some(acc.map_or((x, x), |(min, max)| (min.min(x), max.max(x)))));
                    let price_text = price.map(|(min, max)| if (min - max).abs() < f64::EPSILON { format!("${min:.2}") } else { format!("${min:.2} - ${max:.2}") }).unwrap_or_default();
                    format!("<tr><td>{}</td><td>{}</td><td>{}</td></tr>", encode_text(&p.name), encode_text(&p.id), encode_text(&price_text))
                }).collect::<String>();
                cards.push_str(&format!("<section class=card><h1>Website Products</h1><p>{} products loaded from <code>{}</code>.</p><table><thead><tr><th>Name</th><th>ID</th><th>Price</th></tr></thead><tbody>{}</tbody></table></section>", products.len(), encode_text(path), rows));
            }
            Err(e) => cards.push_str(&format!("<section class='card error'><h1>Products JSON error</h1><pre>{}</pre></section>", encode_text(&e.to_string()))),
        }
    } else {
        cards.push_str("<section class=card><h1>Website Products</h1><p>No products JSON path configured yet. Set <code>products_json_path</code> in config/RustMyAdmin.toml.</p></section>");
    }
    if let Some(url) = &state.config.public_site_url {
        cards.push_str(&format!("<section class=card><h1>Public Site</h1><p><a href=\"{}\">Open configured site</a></p></section>", encode_text(url)));
    }
    Html(ui::layout("Website - RustMyAdmin", Some(&user), cards)).into_response()
}

pub async fn admin_home(State(state): State<AppState>, session: Session) -> impl IntoResponse {
    let Some(user) = auth::current_user(&session).await else { return Redirect::to("/login").into_response(); };
    let mut body = String::new();
    body.push_str("<section class=hero><h1>RustMyAdmin Backend</h1><p>A lean WordPress-style backend for remote website editing without WordPress bloat.</p></section>");
    body.push_str("<section class=grid>");
    body.push_str("<a class=card href='/site/pages'><h2>Pages</h2><p>Edit hero text, page copy, SEO fields, and publish status.</p></a>");
    body.push_str("<a class=card href='/site/settings'><h2>Site settings</h2><p>Update site title, tagline, and nav links.</p></a>");
    body.push_str("<a class=card href='/site'><h2>Products & content</h2><p>Inspect product JSON and site content.</p></a>");
    if user.role.can_admin_db() {
        body.push_str("<a class=card href='/'><h2>Database admin</h2><p>Owner-only MySQL inspection and read-only SQL tools.</p></a>");
    }
    body.push_str("</section>");
    if let Some(url) = &state.config.public_site_url {
        body.push_str(&format!("<section class=card><h2>Live site</h2><p><a href=\"{}\">Open public website</a></p></section>", encode_text(url)));
    }
    Html(ui::layout("Backend - RustMyAdmin", Some(&user), body)).into_response()
}

#[derive(Debug, Deserialize)]
pub struct PageForm {
    pub id: Option<String>,
    pub title: String,
    pub slug: String,
    pub status: String,
    pub hero_title: String,
    pub hero_subtitle: String,
    pub body_markdown: String,
    pub seo_title: String,
    pub seo_description: String,
}

#[derive(Debug, Deserialize)]
pub struct SettingsForm {
    pub site_title: String,
    pub tagline: String,
    pub nav_text: String,
}

pub async fn site_pages(State(state): State<AppState>, session: Session) -> impl IntoResponse {
    let Some(user) = auth::current_user(&session).await else { return Redirect::to("/login").into_response(); };
    let Some(draft_path) = draft_path(&state) else { return missing_cms_config(user).into_response(); };
    match crate::cms::load_or_default(&draft_path).await {
        Ok(content) => {
            let rows = content.pages.iter().map(|p| format!(
                "<tr><td>{}</td><td><code>/{}</code></td><td>{:?}</td><td><a href='/site/pages/{}/edit'>Edit</a></td></tr>",
                encode_text(&p.title), encode_text(&p.slug), p.status, encode_text(&p.id)
            )).collect::<String>();
            let publish = if user.role.can_edit_site() { "<form method='post' action='/site/publish'><button>Publish draft to live site</button></form>" } else { "" };
            Html(ui::layout("Pages - RustMyAdmin", Some(&user), format!(
                "<section class=card><h1>Pages</h1><p><a href='/admin'>← Backend</a> · <a href='/site/pages/new'>New page</a></p><table><thead><tr><th>Title</th><th>Slug</th><th>Status</th><th></th></tr></thead><tbody>{}</tbody></table>{}</section>",
                rows, publish
            ))).into_response()
        }
        Err(e) => error_page(user, e).into_response(),
    }
}

pub async fn site_page_new(State(_state): State<AppState>, session: Session) -> impl IntoResponse {
    let Some(user) = auth::current_user(&session).await else { return Redirect::to("/login").into_response(); };
    if !user.role.can_edit_site() { return Html(ui::deny(&user, "Your account can view the backend, but cannot edit pages.")).into_response(); }
    let page = crate::cms::Page {
        id: uuid::Uuid::new_v4().to_string(),
        title: "New Page".to_string(), slug: "new-page".to_string(), status: crate::cms::PageStatus::Draft,
        hero_title: String::new(), hero_subtitle: String::new(), body_markdown: String::new(), seo_title: String::new(), seo_description: String::new(),
    };
    Html(ui::layout("New page - RustMyAdmin", Some(&user), page_form_html(&page))).into_response()
}

pub async fn site_page_edit(State(state): State<AppState>, session: Session, Path(id): Path<String>) -> impl IntoResponse {
    let Some(user) = auth::current_user(&session).await else { return Redirect::to("/login").into_response(); };
    let Some(draft_path) = draft_path(&state) else { return missing_cms_config(user).into_response(); };
    match crate::cms::load_or_default(&draft_path).await {
        Ok(content) => {
            if let Some(page) = content.pages.into_iter().find(|p| p.id == id) {
                Html(ui::layout(&format!("Edit {} - RustMyAdmin", page.title), Some(&user), page_form_html(&page))).into_response()
            } else {
                Html(ui::layout("Page not found - RustMyAdmin", Some(&user), "<section class=card><h1>Page not found</h1></section>".to_string())).into_response()
            }
        }
        Err(e) => error_page(user, e).into_response(),
    }
}

pub async fn site_page_save(State(state): State<AppState>, session: Session, Form(form): Form<PageForm>) -> impl IntoResponse {
    let Some(user) = auth::current_user(&session).await else { return Redirect::to("/login").into_response(); };
    if !user.role.can_edit_site() { return Html(ui::deny(&user, "Your account cannot save page changes.")).into_response(); }
    let Some(draft_path) = draft_path(&state) else { return missing_cms_config(user).into_response(); };
    match crate::cms::load_or_default(&draft_path).await {
        Ok(mut content) => {
            let status = match form.status.as_str() { "published" => crate::cms::PageStatus::Published, "hidden" => crate::cms::PageStatus::Hidden, _ => crate::cms::PageStatus::Draft };
            let slug = crate::cms::safe_slug(&form.slug);
            let page = crate::cms::Page {
                id: form.id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
                title: form.title, slug, status,
                hero_title: form.hero_title, hero_subtitle: form.hero_subtitle, body_markdown: form.body_markdown,
                seo_title: form.seo_title, seo_description: form.seo_description,
            };
            crate::cms::upsert_page(&mut content, page);
            content.updated_by = user.username.clone();
            content.updated_at = chrono_like_now();
            match crate::cms::save_atomic(&draft_path, &content).await {
                Ok(_) => Redirect::to("/site/pages").into_response(),
                Err(e) => error_page(user, e).into_response(),
            }
        }
        Err(e) => error_page(user, e).into_response(),
    }
}

pub async fn site_settings(State(state): State<AppState>, session: Session) -> impl IntoResponse {
    let Some(user) = auth::current_user(&session).await else { return Redirect::to("/login").into_response(); };
    let Some(draft_path) = draft_path(&state) else { return missing_cms_config(user).into_response(); };
    match crate::cms::load_or_default(&draft_path).await {
        Ok(content) => Html(ui::layout("Site settings - RustMyAdmin", Some(&user), settings_form_html(&content))).into_response(),
        Err(e) => error_page(user, e).into_response(),
    }
}

pub async fn site_settings_save(State(state): State<AppState>, session: Session, Form(form): Form<SettingsForm>) -> impl IntoResponse {
    let Some(user) = auth::current_user(&session).await else { return Redirect::to("/login").into_response(); };
    if !user.role.can_edit_site() { return Html(ui::deny(&user, "Your account cannot save site settings.")).into_response(); }
    let Some(draft_path) = draft_path(&state) else { return missing_cms_config(user).into_response(); };
    match crate::cms::load_or_default(&draft_path).await {
        Ok(mut content) => {
            content.site_title = form.site_title;
            content.tagline = form.tagline;
            content.nav = form.nav_text.lines().filter_map(|line| {
                let (label, href) = line.split_once('|')?;
                Some(crate::cms::NavItem { label: label.trim().to_string(), href: href.trim().to_string() })
            }).collect();
            content.updated_by = user.username.clone();
            content.updated_at = chrono_like_now();
            match crate::cms::save_atomic(&draft_path, &content).await {
                Ok(_) => Redirect::to("/site/settings").into_response(),
                Err(e) => error_page(user, e).into_response(),
            }
        }
        Err(e) => error_page(user, e).into_response(),
    }
}

pub async fn site_publish(State(state): State<AppState>, session: Session) -> impl IntoResponse {
    let Some(user) = auth::current_user(&session).await else { return Redirect::to("/login").into_response(); };
    if !user.role.can_edit_site() { return Html(ui::deny(&user, "Your account cannot publish the website.")).into_response(); }
    let Some(draft_path) = draft_path(&state) else { return missing_cms_config(user).into_response(); };
    let Some(live_path) = &state.config.site_content_path else { return missing_cms_config(user).into_response(); };
    match crate::cms::load_or_default(&draft_path).await {
        Ok(mut content) => {
            content.updated_by = user.username.clone();
            content.updated_at = chrono_like_now();
            match crate::cms::save_atomic(live_path, &content).await {
                Ok(_) => Html(ui::layout("Published - RustMyAdmin", Some(&user), "<section class=card><h1>Published</h1><p>The draft was atomically written to the live content JSON.</p><p><a href='/site/pages'>Back to pages</a></p></section>".to_string())).into_response(),
                Err(e) => error_page(user, e).into_response(),
            }
        }
        Err(e) => error_page(user, e).into_response(),
    }
}

fn draft_path(state: &AppState) -> Option<String> {
    state.config.site_draft_path.clone().or_else(|| state.config.site_content_path.as_ref().map(|p| format!("{}.draft", p)))
}

fn missing_cms_config(user: crate::auth::UserSession) -> Html<String> {
    Html(ui::layout("CMS not configured - RustMyAdmin", Some(&user), "<section class=card><h1>CMS paths not configured</h1><p>Set <code>site_content_path</code> and <code>site_draft_path</code> in <code>config/RustMyAdmin.toml</code>.</p></section>".to_string()))
}

fn page_form_html(page: &crate::cms::Page) -> String {
    let status_options = ["draft", "published", "hidden"].iter().map(|s| {
        let selected = if format!("{:?}", page.status).to_ascii_lowercase() == *s { " selected" } else { "" };
        format!("<option value='{s}'{selected}>{s}</option>")
    }).collect::<String>();
    format!(r#"<section class=card><h1>Edit page</h1><p><a href='/site/pages'>← Pages</a></p>
<form method='post'>
<input type='hidden' name='id' value='{id}'>
<label>Title<input name='title' value='{title}'></label>
<label>Slug<input name='slug' value='{slug}'></label>
<label>Status<select name='status'>{status_options}</select></label>
<label>Hero title<input name='hero_title' value='{hero_title}'></label>
<label>Hero subtitle<input name='hero_subtitle' value='{hero_subtitle}'></label>
<label>Body Markdown<textarea name='body_markdown' rows='14'>{body}</textarea></label>
<label>SEO title<input name='seo_title' value='{seo_title}'></label>
<label>SEO description<textarea name='seo_description' rows='4'>{seo_description}</textarea></label>
<button>Save draft</button>
</form></section>"#,
        id=encode_text(&page.id), title=encode_text(&page.title), slug=encode_text(&page.slug),
        status_options=status_options, hero_title=encode_text(&page.hero_title), hero_subtitle=encode_text(&page.hero_subtitle),
        body=encode_text(&page.body_markdown), seo_title=encode_text(&page.seo_title), seo_description=encode_text(&page.seo_description))
}

fn settings_form_html(content: &crate::cms::SiteContent) -> String {
    let nav = content.nav.iter().map(|n| format!("{}|{}", n.label, n.href)).collect::<Vec<_>>().join("\n");
    format!(r#"<section class=card><h1>Site settings</h1><p><a href='/admin'>← Backend</a></p>
<form method='post'>
<label>Site title<input name='site_title' value='{site_title}'></label>
<label>Tagline<input name='tagline' value='{tagline}'></label>
<label>Navigation <span class=muted>one item per line: Label|/url</span><textarea name='nav_text' rows='10'>{nav}</textarea></label>
<button>Save settings draft</button>
</form></section>"#,
        site_title=encode_text(&content.site_title), tagline=encode_text(&content.tagline), nav=encode_text(&nav))
}

fn chrono_like_now() -> String {
    // Avoid adding a chrono dependency just for a human-readable write marker.
    format!("unix:{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or_default())
}

fn default_database_from_url(url: &str) -> Option<String> {
    url.rsplit('/').next().and_then(|s| s.split('?').next()).filter(|s| !s.is_empty()).map(|s| s.to_string())
}

fn error_page(user: crate::auth::UserSession, err: anyhow::Error) -> Html<String> {
    Html(ui::layout("Error - RustMyAdmin", Some(&user), format!("<section class='card error'><h1>Error</h1><pre>{}</pre></section>", encode_text(&err.to_string()))))
}
