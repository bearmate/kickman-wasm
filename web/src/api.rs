#![allow(unused)]

use anyhow::{Context, Result};
use api::{
    error::ApiErrorResponse,
    league::{LeaguePlayer, TeamPlayer, UserLeague},
};
use gloo_net::http::{Request, Response};
use serde::{Serialize, de::DeserializeOwned};

pub use api::auth::{Role, User};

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
    if response.ok() {
        response
            .json::<Rs>()
            .await
            .map_err(ApiClientError::InvalidResponse)
    } else {
        match response.json::<ApiErrorResponse>().await {
            Ok(error) => Err(ApiClientError::from_api(error)),
            Err(error) => Err(ApiClientError::InvalidResponse(error)),
        }
    }
}

async fn get<Rs: DeserializeOwned>(endpoint: &str) -> std::result::Result<Rs, ApiClientError> {
    let response = Request::get(endpoint)
        .send()
        .await
        .map_err(ApiClientError::Request)?;

    parse_response(response).await
}

async fn post<Rs: DeserializeOwned>(endpoint: &str) -> std::result::Result<Rs, ApiClientError> {
    let response = Request::post(endpoint)
        .send()
        .await
        .map_err(ApiClientError::Request)?;

    parse_response(response).await
}

async fn post_data<Rq, Rs>(endpoint: &str, data: &Rq) -> std::result::Result<Rs, ApiClientError>
where
    Rq: Serialize + ?Sized,
    Rs: DeserializeOwned,
{
    let response = Request::post(endpoint)
        .json(data)
        .map_err(ApiClientError::Request)?
        .send()
        .await
        .map_err(ApiClientError::Request)?;

    parse_response(response).await
}

pub async fn logout() -> Result<()> {
    post(api::auth::endpoints::LOGOUT)
        .await
        .context("logout failed")
}

pub async fn get_session() -> Result<User> {
    let response: api::auth::SessionResponse = get(api::auth::endpoints::SESSION)
        .await
        .context("session query failed")?;
    Ok(response.user)
}

pub async fn get_leagues(season: usize) -> Result<Vec<UserLeague>> {
    let response = get(&api::league::endpoints::leagues(season))
        .await
        .context("leagues query failed")?;
    Ok(response)
}

pub async fn get_players(
    season: usize,
    league: String,
    round: u8,
) -> Result<Option<Vec<LeaguePlayer>>> {
    let response = get(&api::league::endpoints::players(season, &league, round))
        .await
        .context("player query failed")?;
    Ok(response)
}

pub async fn get_team(season: usize, league: String, round: u8) -> Result<Option<Vec<TeamPlayer>>> {
    let response = get(&api::league::endpoints::team(season, &league, round))
        .await
        .context("team query failed")?;
    Ok(response)
}
