use sqlx::prelude::FromRow;

use crate::db::DatabaseConnection;

#[derive(Debug, FromRow)]
pub struct Player {
    pub id: String,
    pub last_name: Option<String>,
    pub first_name: Option<String>,
    pub display_name: Option<String>,
    pub club: Option<String>,
    pub position: String,
    pub price: i64,
    pub manager: Option<String>,
}

#[derive(Debug, FromRow)]
pub struct UserLeague {
    pub id: i64,
    pub name: String,
    pub team_id: i64,
    pub team_name: String,
}

#[derive(Debug, FromRow)]
pub struct TeamPlayer {
    pub id: String,
    pub last_name: Option<String>,
    pub first_name: Option<String>,
    pub display_name: Option<String>,
    pub club: Option<String>,
    pub position: String,
    pub price: i64,
    pub slot: i64,
}

impl DatabaseConnection {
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

    pub async fn get_team(&self, name: &str, league_id: i64) -> Result<Option<i64>, sqlx::Error> {
        sqlx::query_scalar(
            r#"
            SELECT id
            FROM teams
            WHERE name = ?
              AND league_id = ?
            "#,
        )
        .bind(name)
        .bind(league_id)
        .fetch_optional(&self.pool)
        .await
    }

    pub async fn get_user_team(
        &self,
        user: &str,
        league_id: i64,
    ) -> Result<Option<i64>, sqlx::Error> {
        sqlx::query_scalar(
            r#"
            SELECT id
            FROM teams
            WHERE username = ?
              AND league_id = ?
            "#,
        )
        .bind(user)
        .bind(league_id)
        .fetch_optional(&self.pool)
        .await
    }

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

    pub async fn get_team_players(
        &self,
        team_id: i64,
        round: i64,
    ) -> Result<Vec<TeamPlayer>, sqlx::Error> {
        sqlx::query_as::<_, TeamPlayer>(
            r#"
            SELECT
                p.id,
                p.last_name,
                p.first_name,
                p.display_name,
                p.club,
                p.position,
                p.price,
                tp.slot
            FROM team_players tp
            JOIN players p
              ON p.id = tp.player_id
             AND p.season = tp.season
             AND p.round = tp.round
            WHERE tp.team_id = ?
              AND tp.round = ?
            "#,
        )
        .bind(team_id)
        .bind(round)
        .fetch_all(&self.pool)
        .await
    }

    pub async fn update_team<F, E>(
        &self,
        league_id: i64,
        team_id: i64,
        season: i64,
        round: i64,
        players: &[(String, i64)],
        validation: F,
    ) -> Result<Result<(), E>, sqlx::Error>
    where
        F: FnOnce(&[(Player, i64)]) -> Result<(), E>,
    {
        // start an atomic transaction with server-side validation function
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;

        // query current infos about the selected players
        let mut player_infos = Vec::with_capacity(players.len());
        for (player_id, slot) in players {
            let info = sqlx::query_as::<_, Player>(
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
                WHERE p.id = ?
                  AND p.season = ?
                  AND p.round = ?
                "#,
            )
            .bind(league_id)
            .bind(player_id)
            .bind(season)
            .bind(round)
            .fetch_one(&mut *tx)
            .await?;

            player_infos.push((info, *slot));
        }

        // call the validation function with the full player infos
        if let Err(error) = validation(&player_infos) {
            // abort transaction and return if anything did not pass validation
            return Ok(Err(error));
        }

        // delete old entries for this team
        sqlx::query(
            r#"
            DELETE FROM team_players
            WHERE team_id = ?
              AND round = ?
            "#,
        )
        .bind(team_id)
        .bind(round)
        .execute(&mut *tx)
        .await?;

        // add new entries for this team
        for (player_id, slot) in players {
            sqlx::query(
                r#"
                INSERT INTO team_players (
                    team_id,
                    league_id,
                    season,
                    round,
                    slot,
                    player_id
                )
                VALUES (?, ?, ?, ?, ?, ?)
                "#,
            )
            .bind(team_id)
            .bind(league_id)
            .bind(season)
            .bind(round)
            .bind(slot)
            .bind(player_id)
            .execute(&mut *tx)
            .await?;
        }

        // finally commit the entire transaction
        tx.commit().await?;

        Ok(Ok(()))
    }
}
