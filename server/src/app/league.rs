use api::league::{LeaguePlayer, Player, Position, TeamPlayer, UserLeague};

use crate::{app::KickMan, error::ApiError};

fn position(s: &str) -> Position {
    match s {
        "goalkeeper" => Position::Goalkeeper,
        "defender" => Position::Defender,
        "midfielder" => Position::Midfielder,
        "forward" => Position::Forward,
        _ => panic!("Unknown position value"),
    }
}

impl KickMan {
    pub async fn get_user_leagues(
        &self,
        user: &str,
        season: usize,
    ) -> Result<Vec<UserLeague>, ApiError> {
        Ok(self
            .database
            .get_user_leagues(user, season as i64)
            .await?
            .into_iter()
            .map(|league| UserLeague {
                name: league.name,
                team: league.team_name,
            })
            .collect())
    }

    pub async fn get_league_players(
        &self,
        league: &str,
        season: usize,
        round: u8,
    ) -> Result<Option<Vec<LeaguePlayer>>, ApiError> {
        let Some(league_id) = self.database.get_league(&league, season as i64).await? else {
            return Ok(None);
        };

        let players = self
            .database
            .get_players(league_id, season as i64, round as i64)
            .await?
            .into_iter()
            .map(|player| LeaguePlayer {
                player: Player {
                    id: player.id,
                    last_name: player.last_name.unwrap_or_default(),
                    first_name: player.first_name.unwrap_or_default(),
                    display_name: player.display_name.unwrap_or_default(),
                    club: player.club,
                    position: position(&player.position),
                    price: player.price as usize,
                },
                manager: player.manager,
            })
            .collect();

        Ok(Some(players))
    }

    pub async fn get_user_team_players(
        &self,
        user: &str,
        season: usize,
        league: &str,
        round: u8,
    ) -> Result<Option<Vec<TeamPlayer>>, ApiError> {
        let Some(league_id) = self.database.get_league(league, season as i64).await? else {
            return Ok(None);
        };

        let Some(team_id) = self.database.get_user_team(user, league_id).await? else {
            return Ok(None);
        };

        let players = self
            .database
            .get_team_players(team_id, round as i64)
            .await?
            .into_iter()
            .map(|player| TeamPlayer {
                player: Player {
                    id: player.id,
                    last_name: player.last_name.unwrap_or_default(),
                    first_name: player.first_name.unwrap_or_default(),
                    display_name: player.display_name.unwrap_or_default(),
                    club: player.club,
                    position: position(&player.position),
                    price: player.price as usize,
                },
                slot: player.slot as u8,
            })
            .collect();

        Ok(Some(players))
    }
}
