use axum::Json;
use axum::extract::{FromRequestParts, State};
use axum::http::header::{COOKIE, SET_COOKIE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use sc_app::Scope;
use serde::Deserialize;

use crate::state::Shared;
use crate::token;

#[derive(Deserialize)]
pub struct Login {
    token: String,
}

pub async fn login(State(shared): State<Shared>, Json(login): Json<Login>) -> Response {
    let Some(scope) = shared.pending.take(&login.token) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let session = token::random_hex();
    shared
        .sessions
        .lock()
        .unwrap()
        .insert(session.clone(), scope);
    let cookie = format!(
        "{}={session}; HttpOnly; SameSite=Strict; Path=/",
        shared.cookie_name
    );
    (StatusCode::NO_CONTENT, [(SET_COOKIE, cookie)]).into_response()
}

pub struct Session(pub Scope);

impl FromRequestParts<Shared> for Session {
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, shared: &Shared) -> Result<Self, StatusCode> {
        let session =
            cookie(&parts.headers, &shared.cookie_name).ok_or(StatusCode::UNAUTHORIZED)?;
        let sessions = shared.sessions.lock().unwrap();
        sessions
            .get(session)
            .map(|scope| Session(*scope))
            .ok_or(StatusCode::UNAUTHORIZED)
    }
}

fn cookie<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|line| line.to_str().ok())
        .flat_map(|line| line.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value)
}
