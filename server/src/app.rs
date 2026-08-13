use crate::{db::DatabaseConnection, web::Frontend};

pub mod auth;
pub mod league;

pub struct KickMan {
    pub database: DatabaseConnection,
    pub frontend: Frontend,
}
