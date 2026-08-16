use api::error::{ApiErrorCode, ApiErrorResponse};
use rocket::{
    Request,
    http::Status,
    response::{self, Responder},
    serde::json::Json,
};

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("invalid username or password")]
    InvalidCredentials,

    #[error("invalid request")]
    InvalidRequest,

    #[error("team builder error")]
    TeamBuilderError(String),

    #[error("authentication is required")]
    NotAuthenticated,

    #[error("the user is not authorized")]
    NotAuthorized,

    #[error("database operation failed")]
    Database(#[from] sqlx::Error),

    #[error("password verification failed")]
    Password,

    #[error("internal error")]
    Internal,
}

impl ApiError {
    fn response(&self) -> (Status, ApiErrorResponse) {
        match self {
            Self::InvalidCredentials => (
                Status::Unauthorized,
                ApiErrorResponse::new(
                    ApiErrorCode::InvalidCredentials,
                    "Invalid username or password.",
                ),
            ),

            Self::InvalidRequest => (
                Status::BadRequest,
                ApiErrorResponse::new(
                    ApiErrorCode::InvalidRequest,
                    "Request requirements not found.",
                ),
            ),

            Self::TeamBuilderError(err) => {
                rocket::error!("teambuilder error: {err}");
                (
                    Status::BadRequest,
                    ApiErrorResponse::new(
                        ApiErrorCode::InvalidRequest,
                        format!("TeamBuilder error: {err}"),
                    ),
                )
            }

            Self::NotAuthenticated => (
                Status::Unauthorized,
                ApiErrorResponse::new(
                    ApiErrorCode::NotAuthenticated,
                    "Authentication is required.",
                ),
            ),

            Self::NotAuthorized => (
                Status::Forbidden,
                ApiErrorResponse::new(
                    ApiErrorCode::NotAuthorized,
                    "You are not authorized to perform this action.",
                ),
            ),

            Self::Database(error) => {
                rocket::error!("database error: {error}");

                (
                    Status::InternalServerError,
                    ApiErrorResponse::new(
                        ApiErrorCode::InternalError,
                        "An internal error occurred.",
                    ),
                )
            }

            Self::Password | Self::Internal => {
                rocket::error!("authentication internal error: {self}");

                (
                    Status::InternalServerError,
                    ApiErrorResponse::new(
                        ApiErrorCode::InternalError,
                        "An internal error occurred.",
                    ),
                )
            }
        }
    }
}

impl<'r> Responder<'r, 'static> for ApiError {
    fn respond_to(self, request: &'r Request<'_>) -> response::Result<'static> {
        let (status, body) = self.response();

        response::status::Custom(status, Json(body)).respond_to(request)
    }
}
