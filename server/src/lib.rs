pub mod app;
pub mod cookie;
pub mod db;
pub mod error;
pub mod routes;
pub mod web;

use std::path::PathBuf;

use app::KickMan;
use rocket::{Build, Rocket};

#[derive(Debug, serde::Deserialize)]
struct KickManConfig {
    data_dir: PathBuf,
    web_dir: PathBuf,
}

pub async fn build_rocket() -> anyhow::Result<Rocket<Build>> {
    let figment = rocket::Config::figment();
    let config = figment
        .extract_inner::<KickManConfig>("kickman")
        .expect("invalid kickman configuration");

    let database = db::DatabaseConnection::initialize(config.data_dir).await?;
    let frontend = web::Frontend::initialize(config.web_dir);

    let app = KickMan { database, frontend };

    Ok(rocket::custom(figment)
        .manage(app)
        .mount("/", routes::all()))
}
