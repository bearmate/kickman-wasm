use api::{League, Role, Team, User};

use crate::{
    app::{KickMan, auth::hash},
    error::ApiError,
};

impl KickMan {
    pub async fn get_users(&self) -> Result<Vec<User>, ApiError> {
        Ok(self
            .database
            .get_users()
            .await?
            .into_iter()
            .map(|user| User {
                username: user.username,
                display_name: user.display_name,
                role: match user.role.as_str() {
                    "admin" => Role::Admin,
                    "manager" => Role::Manager,
                    _ => panic!("Unknown role"),
                },
            })
            .collect())
    }

    pub async fn add_user(
        &self,
        username: &str,
        display_name: &str,
        password: &str,
        role: Role,
    ) -> Result<(), ApiError> {
        let password_hash = hash(password).map_err(|err| {
            rocket::error!("password hash error: {err}");
            ApiError::Password
        })?;

        self.database
            .add_user(
                username,
                display_name,
                &password_hash,
                match role {
                    Role::Admin => "admin",
                    Role::Manager => "manager",
                },
            )
            .await?;
        Ok(())
    }

    pub async fn get_leagues(&self, season: usize) -> Result<Vec<League>, ApiError> {
        let leagues = self.database.get_leagues(season as i64).await?;

        let mut result = Vec::with_capacity(leagues.len());
        for league in leagues {
            let teams = self.database.get_teams(league.id).await?;
            let teams = teams
                .into_iter()
                .map(|team| Team {
                    name: team.name,
                    username: team.username,
                })
                .collect();

            let league = League {
                name: league.name,
                teams,
            };

            result.push(league);
        }

        Ok(result)
    }

    pub async fn add_league(&self, name: &str, season: usize) -> Result<(), ApiError> {
        self.database.add_league(name, season as i64).await?;
        Ok(())
    }

    pub async fn add_team(
        &self,
        name: &str,
        league: &str,
        season: usize,
        username: &str,
    ) -> Result<(), ApiError> {
        let Some(league_id) = self.database.get_league(league, season as i64).await? else {
            return Err(ApiError::InvalidRequest);
        };
        self.database.add_team(league_id, username, name).await?;
        Ok(())
    }
}
