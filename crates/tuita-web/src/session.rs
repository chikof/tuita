//! Who is looking and what instance this is, loaded once per request.

use topcoat::{
    Result,
    context::{Cx, context, memoize},
    router::{error::see_other, query_params, request::uri},
};
use tuita_server::auth::MAX_ACCOUNTS;
use tuita_server::dto::{
    AccountDto, AccountsDto, AuthKind, BadgesDto, InstanceDto, MeDto, MeResponse, ProfilesDto,
    Role, UserDto, UserRefDto,
};
use uuid::Uuid;

use crate::{
    api::{self, ApiError, Web},
    cookies, next,
};

/// The shared session cookie of the central account service.
const CENTRAL_SESSION_COOKIE: &str = "auth_session";

/// The signed-in account with what the shell needs around it.
#[derive(Clone, Debug)]
pub(crate) struct Viewer {
    pub(crate) me: MeDto,
    pub(crate) accounts: AccountsDto,
    pub(crate) badges: BadgesDto,
}

/// `GET /instance`.
#[memoize(as_ref)]
pub(crate) async fn instance(cx: &Cx) -> Result<InstanceDto> {
    Ok(api::get::<InstanceDto>(cx, "/instance").await?)
}

/// `GET /me`: the signed-in account, or `None` for a guest. Cheaper than [`viewer`]; the guards
/// and the locale only need this.
#[memoize(as_ref)]
pub(crate) async fn me(cx: &Cx) -> Result<Option<MeDto>> {
    match api::get::<MeResponse>(cx, "/me").await {
        Ok(MeResponse { user }) => Ok(user),
        Err(error) if error.status == axum::http::StatusCode::UNAUTHORIZED => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// The signed-in account, its other accounts and its unread counts; `None` for a guest.
#[memoize(as_ref)]
pub(crate) async fn viewer(cx: &Cx) -> Result<Option<Viewer>> {
    let Some(me) = me(cx).await? else {
        return Ok(None);
    };
    let central = auth_url(cx).await?.is_some();
    let (accounts, badges) = tokio::try_join!(
        accounts_of(cx, central, me.user.id),
        api::get::<BadgesDto>(cx, "/badges"),
    )?;
    Ok(Some(Viewer {
        me: me.clone(),
        accounts,
        badges,
    }))
}

/// The origin of the central account service when this instance signs in through it, else `None`.
///
/// # Errors
///
/// Fails when the instance cannot be loaded.
pub(crate) async fn auth_url(cx: &Cx) -> Result<Option<&str>> {
    let instance = instance(cx).await?;
    Ok(match instance.auth_mode {
        AuthKind::Central => instance.auth_url.as_deref(),
        AuthKind::Local => None,
    })
}

/// The accounts the switcher lists: the ones signed in on this browser, or in central mode the
/// profiles of the one account.
async fn accounts_of(cx: &Cx, central: bool, active: Uuid) -> Result<AccountsDto, ApiError> {
    if !central {
        return api::get::<AccountsDto>(cx, "/accounts").await;
    }
    let profiles = api::get::<ProfilesDto>(cx, "/profiles").await?;
    Ok(AccountsDto {
        accounts: profiles
            .items
            .iter()
            .map(|user| AccountDto {
                user: user_ref(user),
                active: user.id == active,
            })
            .collect(),
        max: u8::try_from(MAX_ACCOUNTS).unwrap_or(5),
    })
}

fn user_ref(user: &UserDto) -> UserRefDto {
    UserRefDto {
        id: user.id,
        handle: user.handle.clone(),
        domain: user.domain.clone(),
        display_name: user.display_name.clone(),
        avatar_url: user.avatar_url.clone(),
        avatar_shape: user.avatar_shape,
        ink: user.ink,
        verified: user.verified,
        bot: user.bot,
        emojis: user.emojis.clone(),
    }
}

/// The central account's profiles when it is signed in at the account service: `None` in local
/// mode and without a valid session.
///
/// # Errors
///
/// Fails when the API does for another reason than a missing session.
pub(crate) async fn central_profiles(cx: &Cx) -> Result<Option<ProfilesDto>> {
    if auth_url(cx).await?.is_none() {
        return Ok(None);
    }
    match api::get::<ProfilesDto>(cx, "/profiles").await {
        Ok(profiles) => Ok(Some(profiles)),
        Err(error) if error.status == axum::http::StatusCode::UNAUTHORIZED => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// In central mode: the visitor holds a session at the account service but has no profile on this
/// instance yet, so `/profiles/new` is where they belong.
///
/// # Errors
///
/// Fails when the API does.
pub(crate) async fn needs_profile(cx: &Cx) -> Result<bool> {
    if cookies::get(cx, CENTRAL_SESSION_COOKIE).is_none() {
        return Ok(false);
    }
    Ok(central_profiles(cx)
        .await?
        .is_some_and(|profiles| profiles.items.is_empty()))
}

/// Where the account service signs the visitor in and sends them back to `next` (a path of this
/// site, default `/`). `None` in local mode.
///
/// # Errors
///
/// Fails when the instance cannot be loaded.
pub(crate) async fn central_login_url(cx: &Cx, next: Option<&str>) -> Result<Option<String>> {
    let Some(auth) = auth_url(cx).await? else {
        return Ok(None);
    };
    let public = &context::<Web>(cx).state.config().public_url;
    let back = format!("{public}{}", next.unwrap_or("/"));
    Ok(Some(format!("{auth}/login?return_to={}", api::enc(&back))))
}

/// The signed-in viewer, or a `303` to `/login?next=<this page>`.
///
/// # Errors
///
/// Redirects a guest; fails when the API does.
pub(crate) async fn member(cx: &Cx) -> Result<&Viewer> {
    match viewer(cx).await? {
        Some(viewer) => Ok(viewer),
        None => {
            let uri = uri(cx);
            Err(see_other(next::login_url(uri.path(), uri.query())).into())
        }
    }
}

/// Moderators and admins.
#[must_use]
pub(crate) fn is_staff(viewer: &Viewer) -> bool {
    viewer.me.role != Role::User
}

#[query_params(error = bad_request)]
struct SignInQuery {
    add: Option<String>,
    next: Option<String>,
}

/// For `/login` and `/signup`: a signed-in visitor without `?add` goes to `?next=` (when it is a
/// safe path) or `/` instead of seeing the form.
///
/// # Errors
///
/// A `303` for a signed-in visitor; fails when the API does.
pub(crate) async fn leave_sign_in_pages(cx: &Cx) -> Result<()> {
    let query = topcoat::router::query_params::<SignInQuery>(cx)?;
    let next = next::safe_next(query.next.as_deref());
    // In central mode there is nothing to add: one session at the account service holds every
    // profile, and its sign-in page is the only one.
    let central = auth_url(cx).await?.is_some();
    if (query.add.is_none() || central) && me(cx).await?.is_some() {
        return Err(see_other(next.unwrap_or_else(|| "/".to_owned())).into());
    }
    if central {
        if needs_profile(cx).await? {
            return Err(see_other("/profiles/new").into());
        }
        if let Some(login) = central_login_url(cx, next.as_deref()).await? {
            return Err(see_other(login).into());
        }
    }
    Ok(())
}
