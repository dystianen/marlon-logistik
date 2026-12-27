use std::path::PathBuf;

use anyhow::Context;

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub bind_addr: String,
    /// Seeded into `users` on startup when the table is empty.
    pub initial_user_emails: Vec<String>,
    /// Given on startup to every user that has no password yet.
    pub initial_password: Option<String>,
    pub cookie_secure: bool,
    pub dev_login: bool,
    pub upload_dir: PathBuf,
    /// Cloudflare R2. Photos go to R2 when all four are set, else to `upload_dir`.
    pub r2_account_id: Option<String>,
    pub r2_bucket: Option<String>,
    pub r2_access_key_id: Option<String>,
    pub r2_secret_access_key: Option<String>,
    /// Web Push (VAPID). Push is on when `VAPID_PRIVATE_KEY` is set; the
    /// public key is derived from it and the subject defaults to `https://DOMAIN`.
    pub vapid_public_key: Option<String>,
    pub vapid_private_key: Option<String>,
    pub vapid_subject: Option<String>,
}

fn env_bool(name: &str, default: bool) -> bool {
    match std::env::var(name) {
        Ok(v) => matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"),
        Err(_) => default,
    }
}

fn env_opt(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

impl Config {
    pub fn from_env() -> anyhow::Result<Config> {
        let vapid_private_key = env_opt("VAPID_PRIVATE_KEY");
        Ok(Config {
            database_url: env_opt("DATABASE_URL").context("DATABASE_URL is required")?,
            bind_addr: env_opt("BIND_ADDR").unwrap_or_else(|| "127.0.0.1:8080".to_string()),
            initial_user_emails: env_opt("INITIAL_USER_EMAILS")
                .map(|v| {
                    v.split(',')
                        .map(|e| e.trim().to_string())
                        .filter(|e| !e.is_empty())
                        .collect()
                })
                .unwrap_or_default(),
            initial_password: std::env::var("INITIAL_PASSWORD")
                .ok()
                .filter(|v| !v.is_empty()),
            cookie_secure: env_bool("COOKIE_SECURE", false),
            dev_login: env_bool("DEV_LOGIN", false),
            upload_dir: env_opt("UPLOAD_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("./uploads")),
            r2_account_id: env_opt("R2_ACCOUNT_ID"),
            r2_bucket: env_opt("R2_BUCKET"),
            r2_access_key_id: env_opt("R2_ACCESS_KEY_ID"),
            r2_secret_access_key: env_opt("R2_SECRET_ACCESS_KEY"),
            vapid_public_key: vapid_private_key
                .as_deref()
                .map(crate::push::public_key_from_private)
                .transpose()?,
            vapid_private_key,
            vapid_subject: env_opt("VAPID_SUBJECT")
                .or_else(|| env_opt("DOMAIN").map(|d| format!("https://{d}"))),
        })
    }

    pub fn for_tests(upload_dir: PathBuf) -> Config {
        Config {
            database_url: "postgres://unused".to_string(),
            bind_addr: "127.0.0.1:0".to_string(),
            initial_user_emails: vec![],
            initial_password: None,
            cookie_secure: false,
            dev_login: true,
            upload_dir,
            r2_account_id: None,
            r2_bucket: None,
            r2_access_key_id: None,
            r2_secret_access_key: None,
            vapid_public_key: None,
            vapid_private_key: None,
            vapid_subject: None,
        }
    }
}
