use sqlx::prelude::FromRow;
use time::{Duration, OffsetDateTime, format_description::well_known::Rfc3339};
use uuid::Uuid;

use super::DatabaseConnection;

pub struct Session {
    pub id: String,
    pub expires_at: OffsetDateTime,
}

#[derive(Debug, FromRow)]
pub struct UserLogin {
    pub username: String,
    pub display_name: String,
    pub password_hash: String,
    pub role: String,
}

#[derive(Debug, FromRow)]
pub struct UserSession {
    pub id: i64,
    pub username: String,
    pub display_name: String,
    pub role: String,
}

impl DatabaseConnection {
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

    pub async fn update_user(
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

    pub async fn get_user_session(
        &self,
        session: &str,
    ) -> Result<Option<UserSession>, sqlx::Error> {
        let now = OffsetDateTime::now_utc();
        let now = now
            .format(&Rfc3339)
            .expect("RFC 3339 formatting cannot fail");

        sqlx::query_as::<_, UserSession>(
            r#"
            SELECT sessions.id, sessions.username, users.display_name, users.role
            FROM sessions
            JOIN users
              ON users.username = sessions.username
            WHERE sessions.id = ?
              AND sessions.expires_at > ?
            "#,
        )
        .bind(session)
        .bind(now)
        .fetch_optional(&self.pool)
        .await
    }

    pub async fn add_session(&self, username: &str) -> Result<Session, sqlx::Error> {
        let now = OffsetDateTime::now_utc();
        let expires_at = now + Duration::days(30);
        let session_id = Uuid::new_v4().to_string();

        let expiration = expires_at
            .format(&time::format_description::well_known::Rfc3339)
            .unwrap();

        sqlx::query(
            r#"
            INSERT INTO sessions (id, username, expires_at)
            VALUES (?, ?, ?)
            "#,
        )
        .bind(&session_id)
        .bind(username)
        .bind(expiration)
        .execute(&self.pool)
        .await?;

        Ok(Session {
            id: session_id,
            expires_at,
        })
    }

    pub async fn remove_session(&self, session: &str) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            DELETE FROM sessions
            WHERE id = ?
            "#,
        )
        .bind(session)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn cleanup_sessions(&self) -> Result<u64, sqlx::Error> {
        let now = OffsetDateTime::now_utc();
        let now = now
            .format(&Rfc3339)
            .expect("RFC 3339 formatting cannot fail");

        let result = sqlx::query(
            r#"
            DELETE FROM sessions
            WHERE expires_at <= ?
            "#,
        )
        .bind(now)
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected())
    }
}
