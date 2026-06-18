use anyhow::Context;
use serde::{Deserialize, Serialize};
use std::path::Path;
use tokio::fs;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteContent {
    #[serde(default = "default_title")]
    pub site_title: String,
    #[serde(default)]
    pub tagline: String,
    #[serde(default)]
    pub nav: Vec<NavItem>,
    #[serde(default)]
    pub pages: Vec<Page>,
    #[serde(default)]
    pub updated_by: String,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NavItem {
    pub label: String,
    pub href: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    #[serde(default = "new_id")]
    pub id: String,
    pub title: String,
    pub slug: String,
    #[serde(default)]
    pub status: PageStatus,
    #[serde(default)]
    pub hero_title: String,
    #[serde(default)]
    pub hero_subtitle: String,
    #[serde(default)]
    pub body_markdown: String,
    #[serde(default)]
    pub seo_title: String,
    #[serde(default)]
    pub seo_description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PageStatus {
    #[default]
    Draft,
    Published,
    Hidden,
}

fn default_title() -> String { "ÆÐELRIC STUDIOS".to_string() }
fn new_id() -> String { Uuid::new_v4().to_string() }

pub async fn load_or_default(path: &str) -> anyhow::Result<SiteContent> {
    match fs::read_to_string(path).await {
        Ok(raw) => Ok(serde_json::from_str(&raw).context("invalid site content JSON")?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(SiteContent {
            site_title: default_title(),
            tagline: "Build. Secure. Ship.".to_string(),
            nav: vec![
                NavItem { label: "Home".to_string(), href: "/".to_string() },
                NavItem { label: "Games".to_string(), href: "/games".to_string() },
                NavItem { label: "Products".to_string(), href: "/products".to_string() },
                NavItem { label: "Contact".to_string(), href: "/contact".to_string() },
            ],
            pages: vec![Page {
                id: new_id(),
                title: "Home".to_string(),
                slug: "index".to_string(),
                status: PageStatus::Published,
                hero_title: "ÆÐELRIC STUDIOS".to_string(),
                hero_subtitle: "Independent software, games, and security-focused infrastructure.".to_string(),
                body_markdown: "Welcome to the new Rust-powered backend.".to_string(),
                seo_title: "ÆÐELRIC STUDIOS".to_string(),
                seo_description: "Games, software, and secure web infrastructure.".to_string(),
            }],
            updated_by: String::new(),
            updated_at: String::new(),
        }),
        Err(e) => Err(e.into()),
    }
}

pub async fn save_atomic(path: &str, content: &SiteContent) -> anyhow::Result<()> {
    if let Some(parent) = Path::new(path).parent() {
        fs::create_dir_all(parent).await?;
    }
    let tmp = format!("{}.tmp-{}", path, Uuid::new_v4());
    let pretty = serde_json::to_string_pretty(content)?;
    fs::write(&tmp, pretty).await?;
    fs::rename(&tmp, path).await?;
    Ok(())
}

pub fn upsert_page(content: &mut SiteContent, page: Page) {
    if let Some(existing) = content.pages.iter_mut().find(|p| p.id == page.id) {
        *existing = page;
    } else {
        content.pages.push(page);
    }
}

pub fn safe_slug(value: &str) -> String {
    let mut out = value.trim().to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>();
    while out.contains("--") { out = out.replace("--", "-"); }
    out.trim_matches('-').to_string()
}
