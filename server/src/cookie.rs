use api::User;
use rocket::{
    Request, async_trait,
    http::{Cookie, CookieJar, SameSite, Status},
    request::{FromRequest, Outcome},
};
use time::OffsetDateTime;

use crate::{app::KickMan, error::ApiError};

const SESSION_COOKIE: &str = "kickman_session";

pub fn get_session(cookies: &CookieJar<'_>) -> Option<String> {
    Some(cookies.get_private(SESSION_COOKIE)?.value().to_string())
}

pub fn add_session(cookies: &CookieJar<'_>, session: String, expires_at: OffsetDateTime) {
    let cookie = Cookie::build((SESSION_COOKIE, session))
        .path("/")
        .http_only(true)
        .secure(true)
        .same_site(SameSite::Strict)
        .expires(expires_at)
        .build();

    cookies.add_private(cookie);
}

pub fn remove_session(cookies: &CookieJar<'_>) {
    cookies.remove_private(Cookie::build(SESSION_COOKIE).path("/").build());
}

#[derive(Debug, Clone)]
pub struct AuthenticatedUser(pub User);

impl std::ops::Deref for AuthenticatedUser {
    type Target = User;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[async_trait]
impl<'r> FromRequest<'r> for AuthenticatedUser {
    type Error = ApiError;

    async fn from_request(request: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        let Some(state) = request.rocket().state::<KickMan>() else {
            return Outcome::Error((Status::InternalServerError, ApiError::Internal));
        };

        let Some(session) = get_session(request.cookies()) else {
            return Outcome::Error((Status::Unauthorized, ApiError::NotAuthenticated));
        };

        let Some(user) = state.get_user(&session).await else {
            return Outcome::Error((Status::Unauthorized, ApiError::NotAuthenticated));
        };

        Outcome::Success(Self(user))
    }
}

#[derive(Debug, Clone)]
pub struct AuthenticatedAdmin(pub AuthenticatedUser);

impl std::ops::Deref for AuthenticatedAdmin {
    type Target = AuthenticatedUser;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[async_trait]
impl<'r> FromRequest<'r> for AuthenticatedAdmin {
    type Error = ApiError;

    async fn from_request(request: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        match AuthenticatedUser::from_request(request).await {
            Outcome::Success(user) => {
                if user.is_admin() {
                    Outcome::Success(AuthenticatedAdmin(user))
                } else {
                    Outcome::Error((Status::Unauthorized, ApiError::NotAuthorized))
                }
            }
            Outcome::Error(error) => Outcome::Error(error),
            Outcome::Forward(forward) => Outcome::Forward(forward),
        }
    }
}
