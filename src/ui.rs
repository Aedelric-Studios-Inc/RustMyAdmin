use html_escape::encode_text;
use crate::auth::UserSession;

pub fn layout(title: &str, user: Option<&UserSession>, body: String) -> String {
    let nav = if let Some(u) = user {
        let db_link = if u.role.can_admin_db() { r#"<a href="/">Databases</a>"# } else { "" };
        format!(r#"<nav><b>RustMyAdmin</b><a href="/admin">Backend</a><a href="/site">Website</a>{}<span>{} · {}</span><a href="/logout">Logout</a></nav>"#, db_link, encode_text(&u.username), u.role.as_str())
    } else {
        r#"<nav><b>RustMyAdmin</b></nav>"#.to_string()
    };
    format!(r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{}</title><link rel="stylesheet" href="/static/app.css"></head><body>{}<main>{}</main></body></html>"#, encode_text(title), nav, body)
}

pub fn login(error: Option<&str>) -> String {
    let err = error.map(|e| format!("<p class=error>{}</p>", encode_text(e))).unwrap_or_default();
    layout("Login - RustMyAdmin", None, format!(r#"
<section class="card narrow"><h1>RustMyAdmin</h1><p>Lean Rust/Axum database and website administration dashboard.</p>{}
<form method="post" action="/login"><label>Username<input name="username" autocomplete="username"></label>
<label>Password<input type="password" name="password" autocomplete="current-password"></label>
<button type="submit">Sign in</button></form></section>"#, err))
}

pub fn result_table(columns: &[String], rows: &[Vec<String>]) -> String {
    let head = columns.iter().map(|c| format!("<th>{}</th>", encode_text(c))).collect::<String>();
    let body = rows.iter().map(|r| format!("<tr>{}</tr>", r.iter().map(|v| format!("<td>{}</td>", encode_text(v))).collect::<String>())).collect::<String>();
    format!("<table><thead><tr>{}</tr></thead><tbody>{}</tbody></table>", head, body)
}

pub fn deny(user: &UserSession, message: &str) -> String {
    layout("Permission denied - RustMyAdmin", Some(user), format!("<section class='card error'><h1>Permission denied</h1><p>{}</p></section>", encode_text(message)))
}
