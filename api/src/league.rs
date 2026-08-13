use serde::{Deserialize, Serialize};

pub use crate::auth::Role;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Position {
    Goalkeeper,
    Defender,
    Midfielder,
    Forward,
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
    pub manager: Option<String>,
}

#[derive(Debug, Clone)]
pub struct League {
    pub name: String,
    pub players: Vec<Player>,
}
