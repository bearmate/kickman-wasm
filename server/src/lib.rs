pub mod app;
pub mod cookie;
pub mod db;
pub mod error;
pub mod routes;
pub mod web;

use std::path::PathBuf;

use app::KickMan;
use rocket::{Build, Rocket};

pub async fn build_rocket() -> anyhow::Result<Rocket<Build>> {
    let data_dir = std::env::var_os("KICKMAN_DATA_DIR")
        .map(PathBuf::from)
        .expect("Missing data dir");
    let web_dir = std::env::var_os("KICKMAN_WEB_DIR")
        .map(PathBuf::from)
        .expect("Missing web directory");

    let database = db::DatabaseConnection::initialize(data_dir).await?;
    let frontend = web::Frontend::initialize(web_dir);

    let app = KickMan { database, frontend };
    Ok(rocket::build().manage(app).mount("/", routes::all()))
}
