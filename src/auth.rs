use argon2::{Argon2, PasswordHash, PasswordVerifier};
use serde::{Deserialize, Serialize};
use tower_sessions::Session;

pub const SESSION_USER_KEY: &str = "rustmyadmin_user";
pub const SESSION_ROLE_KEY: &str = "rustmyadmin_role";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Viewer,
    Editor,
    Owner,
}

impl Role {
    pub fn can_edit_site(self) -> bool { matches!(self, Role::Editor | Role::Owner) }
    pub fn can_admin_db(self) -> bool { matches!(self, Role::Owner) }
    pub fn as_str(self) -> &'static str {
        match self { Role::Viewer => "viewer", Role::Editor => "editor", Role::Owner => "owner" }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSession {
    pub username: String,
    pub role: Role,
}

#[derive(Debug, Deserialize)]
pub struct LoginForm {
    pub username: String,
    pub password: String,
}

pub async fn login_session(session: &Session, username: &str, role: Role) -> anyhow::Result<()> {
    session.insert(SESSION_USER_KEY, username).await?;
    session.insert(SESSION_ROLE_KEY, role).await?;
    Ok(())
}

pub async fn logout_session(session: &Session) -> anyhow::Result<()> {
    session.remove::<String>(SESSION_USER_KEY).await?;
    session.remove::<Role>(SESSION_ROLE_KEY).await?;
    Ok(())
}

pub async fn current_user(session: &Session) -> Option<UserSession> {
    let username = session.get::<String>(SESSION_USER_KEY).await.ok().flatten()?;
    let role = session.get::<Role>(SESSION_ROLE_KEY).await.ok().flatten().unwrap_or(Role::Viewer);
    Some(UserSession { username, role })
}

pub fn verify_password(password: &str, expected_hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(expected_hash) else { return false; };
    Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok()
}
