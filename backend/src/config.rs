use std::path::PathBuf;

use anyhow::Context;

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub bind_addr: String,
    pub google_client_id: Option<String>,
    /// Seeded into `users` on startup when the table is empty.
    pub initial_user_emails: Vec<String>,
    pub cookie_secure: bool,
    pub dev_login: bool,
    pub upload_dir: PathBuf,
    /// Web Push (VAPID). Push is off unless all three are set.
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
        Ok(Config {
            database_url: env_opt("DATABASE_URL").context("DATABASE_URL is required")?,
            bind_addr: env_opt("BIND_ADDR").unwrap_or_else(|| "127.0.0.1:8080".to_string()),
            google_client_id: env_opt("GOOGLE_CLIENT_ID"),
            initial_user_emails: env_opt("INITIAL_USER_EMAILS")
                .map(|v| {
                    v.split(',')
                        .map(|e| e.trim().to_string())
                        .filter(|e| !e.is_empty())
                        .collect()
                })
                .unwrap_or_default(),
            cookie_secure: env_bool("COOKIE_SECURE", false),
            dev_login: env_bool("DEV_LOGIN", false),
            upload_dir: env_opt("UPLOAD_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("./uploads")),
            vapid_public_key: env_opt("VAPID_PUBLIC_KEY"),
            vapid_private_key: env_opt("VAPID_PRIVATE_KEY"),
            vapid_subject: env_opt("VAPID_SUBJECT"),
        })
    }

    pub fn for_tests(upload_dir: PathBuf) -> Config {
        Config {
            database_url: "postgres://unused".to_string(),
            bind_addr: "127.0.0.1:0".to_string(),
            google_client_id: Some("test-client".to_string()),
            initial_user_emails: vec![],
            cookie_secure: false,
            dev_login: true,
            upload_dir,
            vapid_public_key: None,
            vapid_private_key: None,
            vapid_subject: None,
        }
    }
}
