mod app;
#[cfg(test)]
mod architecture;
#[cfg(test)]
mod erd;
mod features;
mod icons;
#[cfg(test)]
mod roadmap;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("DATABASE_URL").map_err(|_| "DATABASE_URL is not set")?;
    let pool = sqlx::PgPool::connect(&url).await?;
    features::db::init(pool).await?;
    topcoat::start(app::router()?).await?;
    Ok(())
}
