use std::collections::HashMap;

use api::builder::{LeaguePlayer, TeamPlayer, UserLeague};
use api::{Player, Position};
use iter_tools::Itertools;

use crate::{app::KickMan, error::ApiError};

fn position(s: &str) -> Position {
    match s.to_lowercase().as_str() {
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
                    last_name: player.last_name,
                    first_name: player.first_name,
                    display_name: player.display_name,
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
                    last_name: player.last_name,
                    first_name: player.first_name,
                    display_name: player.display_name,
                    club: player.club,
                    position: position(&player.position),
                    price: player.price as usize,
                },
                slot: player.slot as u8,
            })
            .collect();

        Ok(Some(players))
    }

    pub async fn update_team_players(
        &self,
        user: &str,
        season: usize,
        league: &str,
        round: u8,
        players: Vec<TeamPlayer>,
    ) -> Result<(), ApiError> {
        let Some(league_id) = self.database.get_league(league, season as i64).await? else {
            return Err(ApiError::InvalidRequest);
        };

        let Some(team_id) = self.database.get_user_team(user, league_id).await? else {
            return Err(ApiError::InvalidRequest);
        };

        let players: Vec<_> = players
            .into_iter()
            .map(|player| (player.player.id, player.slot as i64))
            .collect();

        let user = user.to_string();
        let validate = move |team| validate_team(user, team);

        match self
            .database
            .update_team(
                league_id,
                team_id,
                season as i64,
                round as i64,
                players.as_slice(),
                validate,
            )
            .await?
        {
            Ok(()) => Ok(()),
            Err(err) => Err(ApiError::TeamBuilderError(err)),
        }
    }
}

fn validate_team(
    username: String,
    team: Vec<(crate::db::player::Player, i64)>,
) -> Result<(), String> {
    let mut players = [None; 15];
    let mut clubs = HashMap::new();
    let mut gk_club = None;
    let mut total = 0;

    for (player, slot) in &team {
        // only slots 1..=15
        let Some(player_slot) = players.get_mut(*slot as usize - 1) else {
            return Err(format!("Slot {} is not valid", slot));
        };

        // all players need to have a club
        let Some(club) = player.club.as_ref() else {
            return Err(format!(
                "Player {} has currently no club",
                player.display_name
            ));
        };

        // goalkeepers need to have the same club
        if player.position == "goalkeeper" {
            if let Some(gk_club) = &gk_club {
                if gk_club != &club {
                    return Err(format!("Goalkeepers have different clubs"));
                }
            }

            gk_club = Some(club);
        }

        // count clubs except for slot 15 (GK-R)
        if *slot == 15 {
            *clubs.entry(club).or_insert(0) += 1;
        }

        // check whether the slot matches the position
        match (slot, player.position.to_lowercase().as_str()) {
            (1 | 15, "goalkeeper") => (),
            (2..=4 | 12, "defender") => (),
            (5..=9 | 13, "midfielder") => (),
            (10..=11 | 14, "forward") => (),
            (slot, pos) => return Err(format!("Position {} and slot {} do not match", pos, slot)),
        }

        // check whether a player is already taken
        if let Some(manager) = player.manager.as_ref()
            && manager != &username
        {
            return Err(format!(
                "Player {} is already taken by {}",
                player.display_name, manager
            ));
        }

        // count team price
        total += player.price;

        // no slot may have multiple players
        if player_slot.replace(&player.id).is_some() {
            return Err(format!("Slot {} has multiple players", slot));
        }
    }

    // no player may be used multiple times
    let players = players.into_iter().filter_map(|player| player);
    let player_count = players.clone().count();
    let unique_player_count = players.unique().count();
    if player_count != unique_player_count {
        return Err(format!("Players are used multiple times"));
    }

    // budget may not be exhausted
    if total > 30_000_000 {
        return Err(format!("Budget exhausted"));
    }

    // no club may be used more than 3 times (except slot 15)
    for (club, number) in clubs {
        if number > 3 {
            return Err(format!("Club {} is used more than 3 times", club));
        }
    }

    Ok(())
}
