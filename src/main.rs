mod app;
mod features;
mod icons;

#[tokio::main]
async fn main() {
    topcoat::start(app::router()).await.unwrap();
}
