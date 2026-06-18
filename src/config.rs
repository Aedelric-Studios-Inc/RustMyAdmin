use figment::{providers::{Env, Format, Toml}, Figment};
use serde::Deserialize;
use crate::auth::Role;

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub bind: String,
    pub database_url: String,
    pub admin_username: String,
    pub admin_password_hash: String,
    pub readonly_default: bool,

    /// Additional users for the remote website backend. Give Callum an `editor` account.
    #[serde(default)]
    pub users: Vec<ConfiguredUser>,

    /// SQL connection pool sizing. Keep modest on small VPS/Raspberry Pi deployments.
    #[serde(default = "default_max_connections")]
    pub max_connections: u32,
    #[serde(default = "default_min_connections")]
    pub min_connections: u32,
    #[serde(default = "default_query_limit")]
    pub default_query_limit: u64,
    #[serde(default = "default_max_query_limit")]
    pub max_query_limit: u64,

    /// Website/CMS paths. Drafts are edited remotely; live content is published atomically.
    #[serde(default)]
    pub site_content_path: Option<String>,
    #[serde(default)]
    pub site_draft_path: Option<String>,
    #[serde(default)]
    pub products_json_path: Option<String>,
    #[serde(default)]
    pub public_site_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConfiguredUser {
    pub username: String,
    pub password_hash: String,
    #[serde(default = "default_editor_role")]
    pub role: Role,
}

fn default_editor_role() -> Role { Role::Editor }
fn default_max_connections() -> u32 { 8 }
fn default_min_connections() -> u32 { 1 }
fn default_query_limit() -> u64 { 100 }
fn default_max_query_limit() -> u64 { 500 }

impl AppConfig {
    pub fn load() -> anyhow::Result<Self> {
        let cfg = Figment::new()
            .merge(Toml::file("config/RustMyAdmin.toml"))
            .merge(Env::prefixed("RUSTMYADMIN_").split("__"))
            .extract()?;
        Ok(cfg)
    }

    pub fn verify_login(&self, username: &str, password: &str) -> Option<Role> {
        if username == self.admin_username && crate::auth::verify_password(password, &self.admin_password_hash) {
            return Some(Role::Owner);
        }
        self.users.iter()
            .find(|u| u.username == username && crate::auth::verify_password(password, &u.password_hash))
            .map(|u| u.role)
    }
}
