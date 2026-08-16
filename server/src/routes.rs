use std::path::PathBuf;

use crate::{app::KickMan, cookie::AuthenticatedUser};
use rocket::{Route, State, fs::NamedFile, get, response::Redirect, routes};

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
    routes![app, index]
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
