use api::auth::SessionResponse;
use rocket::{
    Route, State,
    form::{Form, FromForm},
    get,
    http::CookieJar,
    post,
    response::{Redirect, content::RawHtml, status},
    routes,
    serde::json::Json,
};

use crate::{
    app::KickMan,
    cookie::{self, AuthenticatedUser},
    error::ApiError,
};

pub fn routes() -> Vec<Route> {
    routes![get_login, post_login, session, logout]
}

const LOGIN_HTML: &str = include_str!("../../../static/login.html");

#[derive(Debug, FromForm)]
pub struct LoginForm {
    pub username: String,
    pub password: String,
}

#[get("/login")]
pub async fn get_login(
    cookies: &CookieJar<'_>,
    state: &State<KickMan>,
) -> Result<Redirect, RawHtml<&'static str>> {
    if let Some(session) = cookie::get_session(cookies) {
        if let Some(_) = state.get_user(&session).await {
            return Ok(Redirect::to("/app/"));
        }
    }

    Err(RawHtml(LOGIN_HTML))
}

#[post("/login", data = "<form>")]
pub async fn post_login(
    form: Form<LoginForm>,
    cookies: &CookieJar<'_>,
    state: &State<KickMan>,
) -> Result<Redirect, RawHtml<String>> {
    let form = form.into_inner();

    let Ok((session, _)) = state.login(form.username.trim(), form.password).await else {
        let html = LOGIN_HTML.replace(
            "<!--ERROR-->",
            r#"<p class="error">Invalid username or password.</p>"#,
        );

        return Err(RawHtml(html));
    };

    cookie::add_session(cookies, session.id, session.expires_at);
    Ok(Redirect::to("/app/"))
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
