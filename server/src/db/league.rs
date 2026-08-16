use sqlx::prelude::FromRow;

use crate::db::DatabaseConnection;

#[derive(Debug, FromRow)]
pub struct League {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, FromRow)]
pub struct UserLeague {
    pub id: i64,
    pub name: String,
    pub team_id: i64,
    pub team_name: String,
}

impl DatabaseConnection {
    pub async fn get_leagues(&self, season: i64) -> Result<Vec<League>, sqlx::Error> {
        sqlx::query_as::<_, League>(
            r#"
            SELECT id, name
            FROM leagues
            WHERE season = ?
            "#,
        )
        .bind(season)
        .fetch_all(&self.pool)
        .await
    }

    pub async fn add_league(&self, name: &str, season: i64) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO leagues (name, season)
            VALUES (?, ?)
            "#,
        )
        .bind(name)
        .bind(season)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_league(&self, name: &str, season: i64) -> Result<Option<i64>, sqlx::Error> {
        sqlx::query_scalar(
            r#"
            SELECT id
            FROM leagues
            WHERE name = ?
              AND season = ?
            "#,
        )
        .bind(name)
        .bind(season)
        .fetch_optional(&self.pool)
        .await
    }

    pub async fn get_user_leagues(
        &self,
        username: &str,
        season: i64,
    ) -> Result<Vec<UserLeague>, sqlx::Error> {
        sqlx::query_as::<_, UserLeague>(
            r#"
            SELECT
                l.id,
                l.name,
                t.id   AS team_id,
                t.name AS team_name
            FROM teams t
            JOIN leagues l
              ON l.id = t.league_id
            WHERE t.username = ?
              AND l.season = ?
            "#,
        )
        .bind(username)
        .bind(season)
        .fetch_all(&self.pool)
        .await
    }
}
