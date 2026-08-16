use serde::{Deserialize, Serialize};

use crate::User;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionResponse {
    pub user: User,
}

pub mod endpoints {
    pub const LOGIN: &str = "/login";
    pub const SESSION: &str = "/session";
    pub const LOGOUT: &str = "/logout";
}
