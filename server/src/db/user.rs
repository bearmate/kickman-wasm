use sqlx::prelude::FromRow;

use crate::db::DatabaseConnection;

#[derive(Debug, FromRow)]
pub struct UserLogin {
    pub username: String,
    pub display_name: String,
    pub password_hash: String,
    pub role: String,
}

#[derive(Debug, FromRow)]
pub struct User {
    pub username: String,
    pub display_name: String,
    pub role: String,
}

impl DatabaseConnection {
    pub async fn get_users(&self) -> Result<Vec<User>, sqlx::Error> {
        sqlx::query_as::<_, User>(
            r#"
            SELECT username, display_name, role
            FROM users
            "#,
        )
        .fetch_all(&self.pool)
        .await
    }

    pub async fn add_user(
        &self,
        username: &str,
        display_name: &str,
        password_hash: &str,
        role: &str,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO users (username, display_name, password_hash, role)
            VALUES (?, ?, ?, ?)
            "#,
        )
        .bind(username)
        .bind(display_name)
        .bind(password_hash)
        .bind(role)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_user_login(&self, username: &str) -> Result<Option<UserLogin>, sqlx::Error> {
        sqlx::query_as::<_, UserLogin>(
            r#"
            SELECT username, display_name, password_hash, role
            FROM users
            WHERE username = ?
            "#,
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await
    }

    pub async fn update_user_info(
        &self,
        username: &str,
        display_name: &str,
        password_hash: &str,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            UPDATE users
            SET display_name  = ?,
                password_hash = ?
            WHERE username = ?
            "#,
        )
        .bind(display_name)
        .bind(password_hash)
        .bind(username)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn update_user_display_name(
        &self,
        username: &str,
        display_name: &str,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
        UPDATE users
        SET display_name  = ?
        WHERE username = ?
        "#,
        )
        .bind(display_name)
        .bind(username)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn update_user_password_hash(
        &self,
        username: &str,
        password_hash: &str,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
        UPDATE users
        SET password_hash  = ?
        WHERE username = ?
        "#,
        )
        .bind(password_hash)
        .bind(username)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
