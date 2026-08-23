use crate::{
    app::auth::{hash, verify},
    db::DatabaseConnection,
    error::ApiError,
    web::Frontend,
};

pub mod admin;
pub mod auth;
pub mod builder;

pub struct KickMan {
    pub database: DatabaseConnection,
    pub frontend: Frontend,
}

impl KickMan {
    pub async fn update_user_display_name(
        &self,
        username: &str,
        display_name: &str,
    ) -> Result<(), ApiError> {
        self.database
            .update_user_display_name(username, display_name)
            .await?;
        Ok(())
    }

    pub async fn update_user_password(
        &self,
        username: &str,
        password: String,
        new_password: String,
    ) -> Result<(), ApiError> {
        let Some(login) = self.database.get_user_login(username).await? else {
            return Err(ApiError::Internal);
        };

        if !verify(password, login.password_hash)
            .await
            .map_err(|_| ApiError::Password)?
        {
            return Err(ApiError::InvalidCredentials);
        };

        let password_hash = hash(&new_password).map_err(|error| {
            rocket::error!("password hash error: {error}");
            ApiError::Password
        })?;

        self.database
            .update_user_password_hash(username, &password_hash)
            .await?;

        Ok(())
    }
}
