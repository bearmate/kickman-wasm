use serde::{Deserialize, Serialize};

use crate::{Team, User};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddUser {
    pub user: User,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddLeague {
    pub name: String,
    pub season: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddTeam {
    pub team: Team,
    pub league: String,
    pub season: usize,
}

pub mod endpoints {
    pub const USERS: &'static str = "/admin/users";
    pub const LEAGUES: &'static str = "/admin/leagues";
    pub const TEAMS: &'static str = "/admin/teams";
}
