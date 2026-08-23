use std::path::PathBuf;

use crate::{app::KickMan, cookie::AuthenticatedUser, error::ApiError};
use api::profile::UpdateProfile;
use rocket::{
    Route, State, fs::NamedFile, get, post, response::Redirect, routes, serde::json::Json,
};

mod admin;
mod auth;
mod builder;

pub fn all() -> Vec<rocket::Route> {
    let mut routes = Vec::new();
    routes.append(&mut auth::routes());
    routes.append(&mut builder::routes());
    routes.append(&mut admin::routes());
    routes.append(&mut self::routes());

    routes
}

fn routes() -> Vec<Route> {
    routes![app, index, profile]
}

#[post("/profile", data = "<request>")]
pub async fn profile(
    user: AuthenticatedUser,
    request: Json<UpdateProfile>,
    state: &State<KickMan>,
) -> Result<(), ApiError> {
    let request = request.into_inner();
    if let Some(password) = request.password {
        state
            .update_user_password(
                &user.username,
                password.current_password,
                password.new_password,
            )
            .await?;
    }

    if let Some(display_name) = request.display_name {
        state
            .update_user_display_name(&user.username, &display_name.display_name)
            .await?;
    }

    Ok(())
}

#[get("/app/<path..>")]
pub async fn app(
    _user: AuthenticatedUser,
    path: PathBuf,
    state: &State<KickMan>,
) -> Option<NamedFile> {
    state.frontend.get(&path).await
}

#[get("/")]
pub fn index(user: Option<AuthenticatedUser>) -> Redirect {
    match user {
        Some(_) => Redirect::to("/app"),
        None => Redirect::to("/login"),
    }
}
