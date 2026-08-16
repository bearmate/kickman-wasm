use api::{Role, User};
use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{SaltString, rand_core::OsRng},
};

use crate::{db::session::Session, error::ApiError};

use super::KickMan;

#[derive(Debug, thiserror::Error)]
pub enum VerifyPasswordError {
    #[error("stored password hash is invalid")]
    InvalidHash,

    #[error("password verification task failed")]
    TaskFailed,
}

pub async fn verify(password: String, encoded_hash: String) -> Result<bool, VerifyPasswordError> {
    // Argon2 is deliberately CPU- and memory-intensive. Keep it off Rocket's
    // asynchronous request worker.
    rocket::tokio::task::spawn_blocking(move || {
        let hash =
            PasswordHash::new(&encoded_hash).map_err(|_| VerifyPasswordError::InvalidHash)?;

        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &hash)
            .is_ok())
    })
    .await
    .map_err(|_| VerifyPasswordError::TaskFailed)?
}

pub fn hash(password: &str) -> Result<String, argon2::password_hash::Error> {
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)?
        .to_string();

    Ok(hash)
}

impl KickMan {
    pub async fn get_user(&self, session: &str) -> Option<User> {
        let user = match self.database.get_user_session(session).await {
            Ok(Some(user)) => user,
            Ok(None) => return None,
            Err(err) => {
                rocket::error!("get_user_session: {}", err);
                return None;
            }
        };

        Some(User {
            username: user.username,
            display_name: user.display_name,
            role: match user.role.as_str() {
                "admin" => Role::Admin,
                "manager" => Role::Manager,
                _ => panic!("Unknown role"),
            },
        })
    }

    pub async fn update_user(
        &self,
        session: &str,
        display_name: String,
        password: String,
    ) -> Result<(), ApiError> {
        if let Some(user) = self.get_user(session).await {
            let password_hash = hash(&password).map_err(|error| {
                rocket::error!("password hash error: {error}");
                ApiError::Password
            })?;

            self.database
                .update_user_info(&user.username, &display_name, &password_hash)
                .await?;
        }

        Ok(())
    }

    pub async fn login(
        &self,
        username: &str,
        password: String,
    ) -> Result<(Session, User), ApiError> {
        self.database.cleanup_sessions().await?;

        let Some(user) = self.database.get_user_login(username).await? else {
            return Err(ApiError::InvalidCredentials);
        };

        if !verify(password, user.password_hash)
            .await
            .map_err(|error| {
                rocket::error!("password verification error: {error}");
                ApiError::Password
            })?
        {
            return Err(ApiError::InvalidCredentials);
        }

        let session = self.database.add_session(&user.username).await?;
        let user = User {
            username: user.username,
            display_name: user.display_name,
            role: match user.role.as_str() {
                "admin" => Role::Admin,
                "manager" => Role::Manager,
                _ => panic!("Unknown role"),
            },
        };

        Ok((session, user))
    }

    pub async fn logout(&self, session: &str) -> Result<(), ApiError> {
        self.database.remove_session(session).await?;
        Ok(())
    }
}
