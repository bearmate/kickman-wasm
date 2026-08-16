use api::builder::{LeaguePlayer, TeamPlayer, UpdateTeam, UserLeague};
use rocket::{Route, State, get, post, routes, serde::json::Json};

use crate::{app::KickMan, cookie::AuthenticatedUser, error::ApiError};

pub fn routes() -> Vec<Route> {
    routes![get_leagues, get_players, get_team, post_team]
}

#[get("/leagues?<season>")]
pub async fn get_leagues(
    user: AuthenticatedUser,
    season: usize,
    state: &State<KickMan>,
) -> Result<Json<Vec<UserLeague>>, ApiError> {
    state
        .get_user_leagues(&user.username, season)
        .await
        .map(Json)
}

#[get("/players?<season>&<league>&<round>")]
pub async fn get_players(
    _user: AuthenticatedUser,
    season: usize,
    league: &str,
    round: u8,
    state: &State<KickMan>,
) -> Result<Json<Option<Vec<LeaguePlayer>>>, ApiError> {
    state
        .get_league_players(league, season, round)
        .await
        .map(Json)
}

#[get("/team?<season>&<league>&<round>")]
pub async fn get_team(
    user: AuthenticatedUser,
    season: usize,
    league: &str,
    round: u8,
    state: &State<KickMan>,
) -> Result<Json<Option<Vec<TeamPlayer>>>, ApiError> {
    state
        .get_user_team_players(&user.username, season, league, round)
        .await
        .map(Json)
}

#[post("/team", data = "<request>")]
pub async fn post_team(
    user: AuthenticatedUser,
    request: Json<UpdateTeam>,
    state: &State<KickMan>,
) -> Result<(), ApiError> {
    let UpdateTeam {
        league,
        season,
        round,
        players,
    } = request.into_inner();

    state
        .update_team_players(&user.username, season, &league, round, players)
        .await
}
