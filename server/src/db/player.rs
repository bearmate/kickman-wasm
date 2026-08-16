use sqlx::prelude::FromRow;

use crate::db::DatabaseConnection;

#[derive(Debug, FromRow)]
pub struct Player {
    pub id: String,
    pub last_name: String,
    pub first_name: String,
    pub display_name: String,
    pub club: Option<String>,
    pub position: String,
    pub price: i64,
    pub manager: Option<String>,
}

impl DatabaseConnection {
    pub async fn get_players(
        &self,
        league_id: i64,
        season: i64,
        round: i64,
    ) -> Result<Vec<Player>, sqlx::Error> {
        sqlx::query_as::<_, Player>(
            r#"
            SELECT
                p.id,
                p.last_name,
                p.first_name,
                p.display_name,
                p.club,
                p.position,
                p.price,
                t.username AS manager
            FROM players p
            LEFT JOIN team_players tp
              ON tp.player_id = p.id
             AND tp.season = p.season
             AND tp.round = p.round
             AND tp.league_id = ?
            LEFT JOIN teams t
              ON t.id = tp.team_id
            WHERE p.season = ?
              AND p.round = ?
            "#,
        )
        .bind(league_id)
        .bind(season)
        .bind(round)
        .fetch_all(&self.pool)
        .await
    }
}
