use crate::{db::DatabaseConnection, web::Frontend};

pub mod admin;
pub mod auth;
pub mod builder;

pub struct KickMan {
    pub database: DatabaseConnection,
    pub frontend: Frontend,
}
