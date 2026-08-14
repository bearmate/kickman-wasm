use std::path::PathBuf;

use crate::{
    app::KickMan,
    cookie::{self, AuthenticatedUser},
    error::ApiError,
};
use api::auth::SessionResponse;
use rocket::{
    State, fs::NamedFile, get, http::CookieJar, post, response::status, routes, serde::json::Json,
};

mod league;
mod login;

pub fn all() -> Vec<rocket::Route> {
    let mut routes = Vec::new();
    routes.append(&mut login::routes());
    routes.append(&mut league::routes());
    routes.append(&mut routes![session, logout, app]);

    routes
}

#[get("/session")]
pub async fn session(user: AuthenticatedUser) -> Json<SessionResponse> {
    Json(SessionResponse { user: user.0 })
}

#[post("/logout")]
pub async fn logout(
    cookies: &CookieJar<'_>,
    state: &State<KickMan>,
) -> Result<status::NoContent, ApiError> {
    if let Some(session) = cookie::get_session(cookies) {
        state.logout(&session).await?;
    }

    cookie::remove_session(cookies);
    Ok(status::NoContent)
}

#[get("/app/<path..>")]
pub async fn app(
    _user: AuthenticatedUser,
    path: PathBuf,
    state: &State<KickMan>,
) -> Option<NamedFile> {
    state.frontend.get(&path).await
}
