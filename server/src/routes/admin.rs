use api::{
    League, User,
    admin::{AddLeague, AddTeam, AddUser},
};
use rocket::{Route, State, get, post, serde::json::Json};

use crate::{app::KickMan, cookie::AuthenticatedAdmin, error::ApiError};

pub fn routes() -> Vec<Route> {
    rocket::routes![get_leagues, get_users, post_league, post_user, post_team]
}

#[get("/admin/leagues?<season>")]
pub async fn get_leagues(
    _user: AuthenticatedAdmin,
    season: usize,
    state: &State<KickMan>,
) -> Result<Json<Vec<League>>, ApiError> {
    state.get_leagues(season).await.map(Json)
}

#[get("/admin/users")]
pub async fn get_users(
    _user: AuthenticatedAdmin,
    state: &State<KickMan>,
) -> Result<Json<Vec<User>>, ApiError> {
    state.get_users().await.map(Json)
}

#[post("/admin/leagues", data = "<request>")]
pub async fn post_league(
    _user: AuthenticatedAdmin,
    request: Json<AddLeague>,
    state: &State<KickMan>,
) -> Result<(), ApiError> {
    let AddLeague { name, season } = request.into_inner();
    state.add_league(&name, season).await
}

#[post("/admin/users", data = "<request>")]
pub async fn post_user(
    _user: AuthenticatedAdmin,
    request: Json<AddUser>,
    state: &State<KickMan>,
) -> Result<(), ApiError> {
    let AddUser { user, password } = request.into_inner();
    state
        .add_user(&user.username, &user.display_name, &password, user.role)
        .await
}

#[post("/admin/teams", data = "<request>")]
pub async fn post_team(
    _user: AuthenticatedAdmin,
    request: Json<AddTeam>,
    state: &State<KickMan>,
) -> Result<(), ApiError> {
    let AddTeam {
        team,
        league,
        season,
    } = request.into_inner();
    state
        .add_team(&team.name, &league, season, &team.username)
        .await
}
