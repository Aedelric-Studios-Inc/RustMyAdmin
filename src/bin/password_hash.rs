use anyhow::Result;
use argon2::{
    password_hash::{PasswordHasher, SaltString},
    Argon2,
};
use rand_core::OsRng;

fn main() -> Result<()> {
    let password = std::env::args()
    .nth(1)
    .expect("Usage: password_hash <password>");

    let salt = SaltString::generate(&mut OsRng);

    let hash = Argon2::default()
    .hash_password(password.as_bytes(), &salt)
    .map_err(|e| anyhow::anyhow!("argon2 hash failed: {e}"))?
    .to_string();

    println!("{hash}");

    Ok(())
}
