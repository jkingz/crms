//! The Postgres pool (ADR 0002). Each feature loads what it stores into memory at startup
//! and writes every change here before showing it.

use std::sync::OnceLock;

use sqlx::PgPool;

use crate::features::{companies, notifications};

static POOL: OnceLock<PgPool> = OnceLock::new();

#[expect(
    clippy::expect_used,
    reason = "main runs db::init before serving; a missing pool is a startup bug"
)]
pub fn pool() -> &'static PgPool {
    POOL.get().expect("db::init ran at startup")
}

/// Migrates, then loads stored data. Call once, before serving.
#[expect(
    clippy::expect_used,
    reason = "a second init is a startup bug, not a runtime error"
)]
pub async fn init(pool: PgPool) -> sqlx::Result<()> {
    sqlx::migrate!().run(&pool).await?;
    POOL.set(pool).expect("db::init runs once");
    companies::load().await?;
    super::users::delete_ended_sessions().await?;
    notifications::load().await
}
