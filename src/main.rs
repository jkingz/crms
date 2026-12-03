mod app;
mod features;
mod icons;

#[tokio::main]
async fn main() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let pool = sqlx::PgPool::connect(&url)
        .await
        .expect("Postgres is reachable");
    features::db::init(pool)
        .await
        .expect("migrations and loading succeed");
    topcoat::start(app::router()).await.unwrap();
}
