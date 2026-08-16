use std::{path::PathBuf, time::Duration};

use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
};

pub mod league;
pub mod player;
pub mod session;
pub mod team;
pub mod user;

#[derive(Debug, Clone)]
pub struct DatabaseConnection {
    pub(crate) pool: SqlitePool,
}

impl DatabaseConnection {
    pub async fn initialize(data_dir: PathBuf) -> anyhow::Result<DatabaseConnection> {
        std::fs::create_dir_all(&data_dir)?;
        let path = data_dir.join("kickman.db");

        let connect_options = SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true)
            .foreign_keys(true)
            .journal_mode(SqliteJournalMode::Wal)
            .synchronous(SqliteSynchronous::Normal)
            .busy_timeout(Duration::from_secs(5));

        let pool = SqlitePoolOptions::new()
            .min_connections(1)
            .max_connections(8)
            .acquire_timeout(Duration::from_secs(5))
            .connect_with(connect_options)
            .await?;

        sqlx::migrate!("./migrations").run(&pool).await?;

        Ok(DatabaseConnection { pool })
    }
}
