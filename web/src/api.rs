#![allow(unused)]

use anyhow::{Context, Result};
use api::{
    League, Team, User,
    builder::{LeaguePlayer, TeamPlayer, UserLeague},
    error::ApiErrorResponse,
};
use gloo_net::http::{Request, Response};
use serde::{Serialize, de::DeserializeOwned};

#[derive(Debug, thiserror::Error)]
enum ApiClientError {
    #[error("the request could not be sent")]
    Request(#[source] gloo_net::Error),

    #[error("the server returned an invalid response")]
    InvalidResponse(#[source] gloo_net::Error),

    #[error("{0}")]
    Api(String),

    #[error("authentication is required")]
    NotAuthenticated,
}

impl ApiClientError {
    pub fn from_api(error: ApiErrorResponse) -> Self {
        use api::error::ApiErrorCode;

        match error.code {
            ApiErrorCode::NotAuthenticated => Self::NotAuthenticated,
            _ => Self::Api(error.message),
        }
    }
}

async fn parse_response<Rs: DeserializeOwned>(
    response: Response,
) -> std::result::Result<Rs, ApiClientError> {
    check_response(response)
        .await?
        .json::<Rs>()
        .await
        .map_err(ApiClientError::InvalidResponse)
}

async fn check_response(response: Response) -> std::result::Result<Response, ApiClientError> {
    if response.ok() {
        Ok(response)
    } else {
        match response.json::<ApiErrorResponse>().await {
            Ok(error) => Err(ApiClientError::from_api(error)),
            Err(error) => Err(ApiClientError::InvalidResponse(error)),
        }
    }
}

async fn get<Rs: DeserializeOwned>(endpoint: &str) -> std::result::Result<Rs, ApiClientError> {
    #[cfg(target_arch = "wasm32")]
    {
        let response = Request::get(endpoint)
            .send()
            .await
            .map_err(ApiClientError::Request)?;

        parse_response(response).await
    }

    // this is only here to fix errors in LSP and never used in practice
    #[cfg(not(target_arch = "wasm32"))]
    Err(ApiClientError::NotAuthenticated)
}

async fn post<Rs: DeserializeOwned>(endpoint: &str) -> std::result::Result<Rs, ApiClientError> {
    #[cfg(target_arch = "wasm32")]
    {
        let response = Request::post(endpoint)
            .send()
            .await
            .map_err(ApiClientError::Request)?;

        parse_response(response).await
    }

    // this is only here to fix errors in LSP and never used in practice
    #[cfg(not(target_arch = "wasm32"))]
    Err(ApiClientError::NotAuthenticated)
}

async fn post_data<Rq>(endpoint: &str, data: &Rq) -> std::result::Result<(), ApiClientError>
where
    Rq: Serialize + ?Sized,
{
    #[cfg(target_arch = "wasm32")]
    {
        let response = Request::post(endpoint)
            .json(data)
            .map_err(ApiClientError::Request)?
            .send()
            .await
            .map_err(ApiClientError::Request)?;

        check_response(response).await?;
        Ok(())
    }

    // this is only here to fix errors in LSP and never used in practice
    #[cfg(not(target_arch = "wasm32"))]
    Err(ApiClientError::NotAuthenticated)
}

pub async fn logout_user() -> Result<()> {
    post(api::auth::endpoints::LOGOUT)
        .await
        .context("logout failed")
}

pub async fn get_user_session() -> Result<User> {
    let response: api::auth::SessionResponse = get(api::auth::endpoints::SESSION)
        .await
        .context("session query failed")?;
    Ok(response.user)
}

pub async fn get_user_leagues(season: usize) -> Result<Vec<UserLeague>> {
    let response = get(&api::builder::endpoints::leagues(season))
        .await
        .context("leagues query failed")?;
    Ok(response)
}

pub async fn get_league_players(
    season: usize,
    league: String,
    round: u8,
) -> Result<Option<Vec<LeaguePlayer>>> {
    let response = get(&api::builder::endpoints::players(season, &league, round))
        .await
        .context("player query failed")?;
    Ok(response)
}

pub async fn get_user_team(
    season: usize,
    league: String,
    round: u8,
) -> Result<Option<Vec<TeamPlayer>>> {
    let response = get(&api::builder::endpoints::team(season, &league, round))
        .await
        .context("team query failed")?;
    Ok(response)
}

pub async fn update_user_team(
    league: String,
    season: usize,
    round: u8,
    players: Vec<TeamPlayer>,
) -> Result<()> {
    let request = api::builder::UpdateTeam {
        league,
        season,
        round,
        players,
    };

    post_data(api::builder::endpoints::TEAM, &request)
        .await
        .context("team update failed")?;

    Ok(())
}

pub async fn update_user_display_name(display_name: String) -> Result<()> {
    let display_name = api::profile::UpdateDisplayName { display_name };
    let request = api::profile::UpdateProfile {
        display_name: Some(display_name),
        ..Default::default()
    };

    post_data(api::profile::endpoints::PROFILE, &request)
        .await
        .context("Display Name Update failed")?;

    Ok(())
}

pub async fn update_user_password(current_password: String, new_password: String) -> Result<()> {
    let password = api::profile::UpdatePassword {
        current_password,
        new_password,
    };
    let request = api::profile::UpdateProfile {
        password: Some(password),
        ..Default::default()
    };

    post_data(api::profile::endpoints::PROFILE, &request)
        .await
        .context("Password Update failed")?;

    Ok(())
}

pub async fn get_users() -> Result<Vec<User>> {
    let response = get(api::admin::endpoints::USERS)
        .await
        .context("admin request to query all users failed")?;
    Ok(response)
}

pub async fn get_leagues(season: usize) -> Result<Vec<League>> {
    let endpoint = format!("{}?season={}", api::admin::endpoints::LEAGUES, season);
    let response = get(&endpoint)
        .await
        .context("admin request to query all leagues failed")?;
    Ok(response)
}

pub async fn add_user(user: User, password: String) -> Result<()> {
    let request = api::admin::AddUser { user, password };

    post_data(api::admin::endpoints::USERS, &request)
        .await
        .context("admin request to add a user failed")?;

    Ok(())
}

pub async fn add_league(name: String, season: usize) -> Result<()> {
    let request = api::admin::AddLeague { name, season };

    post_data(api::admin::endpoints::LEAGUES, &request)
        .await
        .context("admin request to add a league failed")?;

    Ok(())
}

pub async fn add_team(team: Team, league: String, season: usize) -> Result<()> {
    let request = api::admin::AddTeam {
        team,
        league,
        season,
    };

    post_data(api::admin::endpoints::TEAMS, &request)
        .await
        .context("admin request to add a team failed")?;

    Ok(())
}
