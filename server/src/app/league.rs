use api::league::League;

use crate::{app::KickMan, error::ApiError};

pub enum Round {
    First,
    Second,
}

impl Into<i64> for Round {
    fn into(self) -> i64 {
        match self {
            Round::First => 1,
            Round::Second => 2,
        }
    }
}

impl From<i64> for Round {
    fn from(value: i64) -> Self {
        match value {
            1 => Round::First,
            2 => Round::Second,
            _ => panic!("Unexpected round value"),
        }
    }
}

impl KickMan {
    pub async fn get_league(league: &str, season: usize, round: Round) -> Result<League, ApiError> {
        todo!()
    }
}
