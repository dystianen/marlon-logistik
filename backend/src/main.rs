use std::sync::Arc;

use anyhow::Context;
use armada::{
    build_app,
    config::Config,
    domain::users,
    push::{HttpPushSender, NoopPushSender, PushSender},
    state::AppState,
    storage::{LocalStorage, R2Storage, Storage},
};
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let config = Config::from_env()?;
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await
        .context("connect to database")?;
    sqlx::migrate!()
        .run(&pool)
        .await
        .context("run migrations")?;
    let seeded = users::seed_initial(&pool, &config.initial_user_emails)
        .await
        .map_err(|e| anyhow::anyhow!("seed initial users: {e:?}"))?;
    if seeded > 0 {
        tracing::info!(users = seeded, "seeded initial users");
    }
    match &config.initial_password {
        Some(pw) => {
            let n = users::set_missing_passwords(&pool, pw)
                .await
                .map_err(|e| anyhow::anyhow!("set initial passwords: {e:?}"))?;
            if n > 0 {
                tracing::info!(
                    users = n,
                    "gave INITIAL_PASSWORD to users without a password"
                );
            }
        }
        None => {
            let n = users::count_without_password(&pool)
                .await
                .map_err(|e| anyhow::anyhow!("count users: {e:?}"))?;
            if n > 0 {
                tracing::warn!(
                    users = n,
                    "users without a password cannot sign in; set INITIAL_PASSWORD"
                );
            }
        }
    }
    let storage: Arc<dyn Storage> = match (
        &config.r2_account_id,
        &config.r2_bucket,
        &config.r2_access_key_id,
        &config.r2_secret_access_key,
    ) {
        (Some(account), Some(bucket), Some(key_id), Some(secret)) => {
            tracing::info!(bucket = %bucket, "photo storage: cloudflare r2");
            Arc::new(R2Storage::new(account, bucket, key_id, secret)?)
        }
        _ => {
            tracing::info!(dir = %config.upload_dir.display(), "photo storage: local folder");
            Arc::new(LocalStorage::new(config.upload_dir.clone())?)
        }
    };

    let push: Arc<dyn PushSender> = match (&config.vapid_private_key, &config.vapid_subject) {
        (Some(key), Some(subject)) if config.vapid_public_key.is_some() => {
            Arc::new(HttpPushSender::new(key, subject)?)
        }
        _ => Arc::new(NoopPushSender),
    };
    tracing::info!(enabled = config.vapid_private_key.is_some(), "web push");
    let bind_addr = config.bind_addr.clone();
    let state = AppState {
        pool,
        config: Arc::new(config),
        login_limit: Default::default(),
        push,
        storage,
        clock: Arc::new(chrono::Utc::now),
    };
    tokio::spawn(reminder_loop(state.clone()));
    let app = build_app(state);
    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .with_context(|| format!("bind {bind_addr}"))?;
    tracing::info!("listening on {bind_addr}");
    axum::serve(listener, app).await?;
    Ok(())
}

/// Creates reminders at start and then every hour.
async fn reminder_loop(state: AppState) {
    let mut every_hour = tokio::time::interval(std::time::Duration::from_secs(3600));
    loop {
        every_hour.tick().await;
        match armada::domain::reminders::check(&state.pool, state.today()).await {
            Ok(created) => {
                if !created.is_empty() {
                    tracing::info!(count = created.len(), "reminders created");
                }
                armada::api::after_commit(&state, created);
            }
            Err(e) => tracing::warn!("reminder check failed: {e:?}"),
        }
    }
}
