use serde::{Deserialize, Serialize};

pub use crate::auth::Role;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Position {
    Goalkeeper,
    Defender,
    Midfielder,
    Forward,
}

impl Position {
    pub fn label(&self) -> &'static str {
        match self {
            Position::Goalkeeper => "GK",
            Position::Defender => "DEF",
            Position::Midfielder => "MID",
            Position::Forward => "FWD",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub id: String,
    pub last_name: String,
    pub first_name: String,
    pub display_name: String,
    pub club: Option<String>,
    pub position: Position,
    pub price: usize,
}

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

pub mod endpoints {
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
