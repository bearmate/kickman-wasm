use serde::{Deserialize, Serialize};

use crate::Player;
pub use crate::Role;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaguePlayer {
    pub player: Player,
    pub manager: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserLeague {
    pub name: String,
    pub team: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamPlayer {
    pub player: Player,
    pub slot: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateTeam {
    pub league: String,
    pub season: usize,
    pub round: u8,
    pub players: Vec<TeamPlayer>,
}

pub mod endpoints {
    pub const TEAM: &'static str = "/team";

    pub fn leagues(season: usize) -> String {
        format!("/leagues?season={}", season)
    }

    pub fn players(season: usize, league: &str, round: u8) -> String {
        format!(
            "/players?season={}&league={}&round={}",
            season, league, round
        )
    }

    pub fn team(season: usize, league: &str, round: u8) -> String {
        format!("/team?season={}&league={}&round={}", season, league, round)
    }
}
