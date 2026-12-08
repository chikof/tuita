//! Central auth mode: the profiles of the signed-in account, and sign-out.
//!
//! The account service owns sign-up and sign-in; this server owns profiles. One account may hold
//! up to [`MAX_ACCOUNTS`] of them, and the `tuita_profile` cookie says which one is active. These
//! routes replace the local sign-up, sign-in and account switcher, which are not mounted then.

use std::net::Ipv4Addr;

use axum::extract::State;
use axum::http::HeaderMap;
use axum::http::header::SET_COOKIE;
use axum::response::{AppendHeaders, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};

use super::auth::{SHAPES, checked_names, usable_invite};
use crate::auth::central::{self, CentralSession};
use crate::auth::{ApiJson, MAX_ACCOUNTS};
use crate::db::sessions::ClientMeta;
use crate::db::users::{self, me_dto};
use crate::db::{accounts, settings};
use crate::dto::{
    AuthResponse, CreateProfileRequest, LogoutResponse, ProfilesDto, SignupsMode, SwitchRequest,
};
use crate::error::AppError;
use crate::state::AppState;

pub(super) fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/logout", post(logout))
        .route("/profiles", get(list).post(create))
        .route("/profiles/switch", post(switch))
}

/// The central session of the request; `401` without one.
async fn signed_in(state: &AppState, headers: &HeaderMap) -> Result<CentralSession, AppError> {
    central::session(state, headers)
        .await?
        .ok_or(AppError::Unauthorized)
}

async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<ProfilesDto>, AppError> {
    let session = signed_in(&state, &headers).await?;
    let rows = central::profiles(&state, &session.who).await?;
    let Some(viewer) = rows.first().map(|row| row.id) else {
        return Ok(Json(ProfilesDto { items: Vec::new() }));
    };
    Ok(Json(ProfilesDto {
        items: users::dtos(state.db(), viewer, &rows).await?,
    }))
}

async fn create(
    State(state): State<AppState>,
    meta: ClientMeta,
    headers: HeaderMap,
    ApiJson(body): ApiJson<CreateProfileRequest>,
) -> Result<Response, AppError> {
    state
        .limits()
        .check_auth(meta.ip.unwrap_or(Ipv4Addr::UNSPECIFIED.into()))?;
    let session = signed_in(&state, &headers).await?;
    let db = state.db();
    // The account service's sign-up is open; whether this instance takes new profiles is the
    // instance's own sign-up mode.
    let invite = match settings::load(db).await?.signups {
        SignupsMode::Open => None,
        SignupsMode::Closed => {
            return Err(AppError::forbidden(
                "Sign-ups are closed on this instance right now.",
            ));
        }
        SignupsMode::Invite => Some(usable_invite(db, body.invite.as_deref()).await?),
    };
    let (handle, display_name) = checked_names(db, &body.handle, &body.display_name).await?;
    if usize::try_from(central::profile_count(&state, &session.who).await?)
        .is_ok_and(|held| held >= MAX_ACCOUNTS)
    {
        return Err(AppError::bad_request(format!(
            "You can have up to {MAX_ACCOUNTS} profiles."
        )));
    }
    if accounts::handle_taken(db, &handle).await? {
        return Err(AppError::conflict("That handle is taken."));
    }
    let keys = crate::federation::keys::new_pair().await?;
    let user = Box::pin(accounts::create(
        db,
        accounts::NewUser {
            handle,
            display_name,
            password_hash: None,
            auth_account_id: Some(session.who.sub),
            avatar_shape: SHAPES[rand::random_range(0..SHAPES.len())],
            language: None,
            invite,
            keys,
        },
        state.config(),
    ))
    .await?;
    let cookie = central::profile_cookie(state.config(), Some(user.id));
    let user = users::by_id(db, user.id).await?.unwrap_or(user);
    let reply = AuthResponse {
        user: me_dto(db, &user, state.config().domain()).await?,
    };
    Ok((AppendHeaders([(SET_COOKIE, cookie)]), Json(reply)).into_response())
}

async fn switch(
    State(state): State<AppState>,
    headers: HeaderMap,
    ApiJson(body): ApiJson<SwitchRequest>,
) -> Result<Response, AppError> {
    let session = signed_in(&state, &headers).await?;
    let rows = central::profiles(&state, &session.who).await?;
    let Some(user) = rows.into_iter().find(|row| row.id == body.id) else {
        return Err(AppError::Missing("That profile isn\u{2019}t yours."));
    };
    let cookie = central::profile_cookie(state.config(), Some(user.id));
    let reply = AuthResponse {
        user: me_dto(state.db(), &user, state.config().domain()).await?,
    };
    Ok((AppendHeaders([(SET_COOKIE, cookie)]), Json(reply)).into_response())
}

/// Ends the central session, as the account service's contract says: revoke it, drop the cached
/// answer and expire `auth_session` with its `Domain`. The profile cookie goes with it.
async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Result<Response, AppError> {
    let (Some(client), Some(settings)) = (state.central(), central::settings(state.config()))
    else {
        return Err(AppError::NotFound);
    };
    if let Some(token) = central::session_token(&headers) {
        client.revoke_session(token).await;
        client.forget(token);
    }
    let cookies = AppendHeaders([
        (
            SET_COOKIE,
            central::end_session_cookie(state.config(), settings)?,
        ),
        (SET_COOKIE, central::profile_cookie(state.config(), None)),
    ]);
    Ok((cookies, Json(LogoutResponse { switched_to: None })).into_response())
}
