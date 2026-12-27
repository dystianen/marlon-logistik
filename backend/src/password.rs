//! Password hashing (Argon2id) and the rules for a new password.

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};

use crate::error::{validation, AppError, AppResult};

pub const MIN_LEN: usize = 8;
const MAX_LEN: usize = 128;

/// Checks a new password against the length rules.
pub fn validate(password: &str) -> AppResult<()> {
    let n = password.chars().count();
    if n < MIN_LEN {
        return Err(validation(format!("Password minimal {MIN_LEN} karakter")));
    }
    if n > MAX_LEN {
        return Err(validation(format!("Password maksimal {MAX_LEN} karakter")));
    }
    Ok(())
}

/// Hashes on a blocking thread (Argon2 is deliberately slow).
pub async fn hash(password: &str) -> AppResult<String> {
    let password = password.to_owned();
    tokio::task::spawn_blocking(move || {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
            .map_err(|e| AppError::Internal(anyhow::anyhow!("hash password: {e}")))
    })
    .await
    .map_err(|e| AppError::Internal(e.into()))?
}

/// `true` when `password` matches `stored`. With `stored = None` it still does the
/// same work, so a missing account takes as long as a wrong password.
pub async fn verify(password: &str, stored: Option<String>) -> bool {
    let password = password.to_owned();
    tokio::task::spawn_blocking(move || {
        let stored = stored.unwrap_or_else(|| DUMMY_HASH.to_string());
        let Ok(parsed) = PasswordHash::new(&stored) else {
            return false;
        };
        let ok = Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok();
        ok && stored != DUMMY_HASH
    })
    .await
    .unwrap_or(false)
}

/// Argon2id hash of a random string nobody knows.
const DUMMY_HASH: &str =
    "$argon2id$v=19$m=19456,t=2,p=1$c29tZXNhbHRzb21lc2FsdA$6lCFbKe0vOFZ1Ihfm1qs6hTrRZLw8JR/ZsJ2Ue0wF5o";

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn hash_then_verify() {
        let h = hash("rahasia123").await.unwrap();
        assert!(verify("rahasia123", Some(h.clone())).await);
        assert!(!verify("salah12345", Some(h)).await);
        assert!(!verify("apa saja", None).await);
    }

    #[test]
    fn dummy_hash_parses() {
        assert!(PasswordHash::new(DUMMY_HASH).is_ok());
    }

    #[test]
    fn length_rules() {
        assert!(validate("1234567").is_err());
        assert!(validate("12345678").is_ok());
        assert!(validate(&"x".repeat(129)).is_err());
    }
}
