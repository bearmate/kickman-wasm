use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateDisplayName {
    pub display_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatePassword {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProfile {
    pub display_name: Option<UpdateDisplayName>,
    pub password: Option<UpdatePassword>,
}

pub mod endpoints {
    pub const PROFILE: &'static str = "/profile";
}
