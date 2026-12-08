//! Central auth mode: sessions belong to the account service, which this server asks.
//!
//! The browser holds one `auth_session` cookie on the shared parent domain. It is opaque here:
//! [`AuthClient::introspect`] sends it to the service's `/oauth/introspect` and gets back the
//! account, the accounts merged into it and its roles for this client. The answer is cached by the
//! SHA-256 of the token (30 s for an active session, 5 s for an inactive one, 10 000 entries), so
//! a revoked session stops working within 30 s everywhere and at once on this server's own logout.
//!
//! A central account owns several local profiles (`users.auth_account_id`). The `tuita_profile`
//! cookie says which one is active; [`identify`] turns a session into that profile.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use axum::http::HeaderMap;
use axum::http::header::{CONTENT_TYPE, COOKIE, HeaderValue};
use reqwest::redirect;
use serde::Deserialize;
use uuid::Uuid;

use super::{Auth, Credential, cookie, cookie_value, hash_token, plausible};
use crate::config::{AuthMode, CentralAuth, Config};
use crate::db::accounts;
use crate::db::users::UserRow;
use crate::error::AppError;
use crate::net::tls_config;
use crate::state::AppState;

/// The shared session cookie; only the account service sets it.
pub const SESSION_COOKIE: &str = "auth_session";
/// Cookie holding the id of the active profile.
pub const PROFILE_COOKIE: &str = "tuita_profile";

const ACTIVE_TTL: Duration = Duration::from_secs(30);
const INACTIVE_TTL: Duration = Duration::from_secs(5);
const MAX_ENTRIES: usize = 10_000;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);
const UNAVAILABLE: &str = "The account service is not reachable. Try again in a moment.";

/// What the account service says about an active session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Introspection {
    /// The central account.
    pub sub: i64,
    /// Accounts that were merged into `sub`.
    pub aliases: Vec<i64>,
    /// The roles `sub` holds for this client.
    pub roles: Vec<String>,
    /// The central session.
    pub session_id: i64,
}

impl Introspection {
    /// `sub` and every merged account: the owners a profile may be linked to.
    fn owners(&self) -> Vec<i64> {
        std::iter::once(self.sub)
            .chain(self.aliases.iter().copied())
            .collect()
    }

    /// The role this server gives the account: `admin`, else `moderator`, else `user`.
    #[must_use]
    pub fn staff_role(&self) -> &'static str {
        let has = |name: &str| self.roles.iter().any(|role| role == name);
        if has("admin") {
            "admin"
        } else if has("moderator") {
            "moderator"
        } else {
            "user"
        }
    }
}

/// The RFC 7662 answer, loosely typed: an inactive token carries only `active`. Ids are decimal
/// strings on the wire, because snowflakes exceed what JSON numbers hold exactly.
#[derive(Deserialize)]
struct Answer {
    active: bool,
    sub: Option<String>,
    #[serde(default)]
    aliases: Vec<String>,
    #[serde(default)]
    roles: Vec<String>,
    session_id: Option<String>,
}

impl Answer {
    /// The account behind an active answer; `None` for an inactive one or one without ids.
    fn into_introspection(self) -> Option<Introspection> {
        let id = |text: &str| text.parse::<i64>().ok();
        if !self.active {
            return None;
        }
        Some(Introspection {
            sub: id(self.sub.as_deref()?)?,
            aliases: self
                .aliases
                .iter()
                .map(|alias| id(alias))
                .collect::<Option<_>>()?,
            roles: self.roles,
            session_id: id(self.session_id.as_deref()?)?,
        })
    }
}

struct Entry {
    until: Instant,
    who: Option<Arc<Introspection>>,
}

/// The account service client of one server.
pub struct AuthClient {
    http: reqwest::Client,
    introspect_url: String,
    revoke_url: String,
    client_id: Box<str>,
    client_secret: Box<str>,
    cache: Mutex<HashMap<[u8; 32], Entry>>,
}

impl std::fmt::Debug for AuthClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AuthClient")
            .field("introspect_url", &self.introspect_url)
            .finish_non_exhaustive()
    }
}

impl AuthClient {
    /// Builds the client for `central`. It talks to `AUTH_URL` only, which an operator wrote,
    /// so it may be a private address that [`crate::net::SafeClient`] would refuse.
    ///
    /// # Panics
    ///
    /// When the bundled TLS settings are unusable, which every test that creates an `AppState`
    /// in central mode catches.
    #[must_use]
    pub fn new(central: &CentralAuth) -> Self {
        let http = reqwest::Client::builder()
            .tls_backend_preconfigured(tls_config())
            .redirect(redirect::Policy::none())
            .no_proxy()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .expect("the TLS settings are fixed at build time");
        Self {
            http,
            introspect_url: format!("{}/oauth/introspect", central.url),
            revoke_url: format!("{}/oauth/revoke", central.url),
            client_id: central.client_id.clone(),
            client_secret: central.client_secret.clone(),
            cache: Mutex::new(HashMap::new()),
        }
    }

    /// The account behind the session `token`, or `None` when it is not active.
    ///
    /// # Errors
    ///
    /// `503` when the account service cannot be reached or answers anything but a `200`: an
    /// outage never reads as "signed out".
    pub async fn introspect(&self, token: &str) -> Result<Option<Arc<Introspection>>, AppError> {
        let key = hash_token(token);
        let now = Instant::now();
        if let Some(entry) = self.lock().get(&key).filter(|entry| entry.until > now) {
            return Ok(entry.who.clone());
        }
        let body = self.post(&self.introspect_url, token).await?;
        let answer: Answer = serde_json::from_slice(&body).map_err(|err| {
            tracing::error!(error = %err, "the account service sent an unreadable introspection");
            AppError::Unavailable(UNAVAILABLE)
        })?;
        let who = answer.into_introspection().map(Arc::new);
        let ttl = if who.is_some() {
            ACTIVE_TTL
        } else {
            INACTIVE_TTL
        };
        self.store(key, ttl, who.clone());
        Ok(who)
    }

    /// Ends the session `token` at the account service. A failure is logged and otherwise
    /// ignored: the cookie is dropped either way, and the session still ends within its cache time.
    pub async fn revoke_session(&self, token: &str) {
        if let Err(err) = self.post(&self.revoke_url, token).await {
            tracing::warn!(error = %err, "cannot revoke a session at the account service");
        }
    }

    /// Drops the cached answer for `token`.
    pub fn forget(&self, token: &str) {
        self.lock().remove(&hash_token(token));
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<[u8; 32], Entry>> {
        self.cache.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn store(&self, key: [u8; 32], ttl: Duration, who: Option<Arc<Introspection>>) {
        let now = Instant::now();
        let mut cache = self.lock();
        if cache.len() >= MAX_ENTRIES && !cache.contains_key(&key) {
            cache.retain(|_, entry| entry.until > now);
            if cache.len() >= MAX_ENTRIES {
                return;
            }
        }
        cache.insert(
            key,
            Entry {
                until: now + ttl,
                who,
            },
        );
    }

    /// `POST`s `token=<token>&token_type_hint=session` with the client's Basic credentials and
    /// returns the body of a `200`.
    async fn post(&self, url: &str, token: &str) -> Result<Vec<u8>, AppError> {
        let form = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("token", token)
            .append_pair("token_type_hint", "session")
            .finish();
        let response = self
            .http
            .post(url)
            .basic_auth(&*self.client_id, Some(&*self.client_secret))
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(form)
            .send()
            .await
            .map_err(|err| {
                tracing::error!(error = %err, "cannot reach the account service");
                AppError::Unavailable(UNAVAILABLE)
            })?;
        let status = response.status();
        if !status.is_success() {
            tracing::error!(%status, "the account service refused the request");
            return Err(AppError::Unavailable(UNAVAILABLE));
        }
        response
            .bytes()
            .await
            .map(|bytes| bytes.to_vec())
            .map_err(|err| {
                tracing::error!(error = %err, "cannot read the account service answer");
                AppError::Unavailable(UNAVAILABLE)
            })
    }
}

/// The central session of a request.
pub struct CentralSession {
    /// What the account service says about it.
    pub who: Arc<Introspection>,
    /// The `auth_session` token.
    pub token: String,
}

/// The `auth_session` token of a request, when it looks like one.
#[must_use]
pub fn session_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .find_map(|raw| cookie_value(raw, SESSION_COOKIE))
        .filter(|token| plausible(token))
}

/// The active central session of a request. `None` in local mode, without a cookie and for a
/// session the account service no longer knows.
///
/// # Errors
///
/// `503` when the account service cannot be asked.
pub async fn session(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<Option<CentralSession>, AppError> {
    let Some(client) = state.central() else {
        return Ok(None);
    };
    let Some(token) = session_token(headers) else {
        return Ok(None);
    };
    Ok(client.introspect(token).await?.map(|who| CentralSession {
        who,
        token: token.to_owned(),
    }))
}

/// The live profiles of `who`, oldest first. Profiles still linked to an account that was merged
/// into `who` move over first: Tuita holds several profiles per account, so it adopts them all.
///
/// # Errors
///
/// Database failures.
pub async fn profiles(state: &AppState, who: &Introspection) -> Result<Vec<UserRow>, AppError> {
    if !who.aliases.is_empty() {
        accounts::adopt_aliases(state.db(), who.sub, &who.aliases).await?;
    }
    accounts::central_profiles(state.db(), &[who.sub]).await
}

/// How many profiles `who` holds, suspended ones included.
///
/// # Errors
///
/// Database failures.
pub async fn profile_count(state: &AppState, who: &Introspection) -> Result<i64, AppError> {
    accounts::central_profile_count(state.db(), &who.owners()).await
}

/// The profile the `tuita_profile` cookie names when `profiles` holds it, else the first.
#[must_use]
pub fn active_profile(profiles: Vec<UserRow>, headers: &HeaderMap) -> Option<UserRow> {
    let wanted: Option<Uuid> = headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .find_map(|raw| cookie_value(raw, PROFILE_COOKIE))
        .and_then(|raw| raw.parse().ok());
    let at = wanted
        .and_then(|id| profiles.iter().position(|profile| profile.id == id))
        .unwrap_or(0);
    profiles.into_iter().nth(at)
}

/// The signed-in profile of a request in central mode, with the staff role the account service
/// grants. `None` when there is no session, or the account has no profile yet.
///
/// # Errors
///
/// `503` when the account service cannot be asked; database failures.
pub(super) async fn identify(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<Option<Auth>, AppError> {
    let Some(session) = session(state, headers).await? else {
        return Ok(None);
    };
    let profiles = profiles(state, &session.who).await?;
    let Some(mut user) = active_profile(profiles, headers) else {
        return Ok(None);
    };
    // Roles live at the account service; the stored column stays what it was.
    session.who.staff_role().clone_into(&mut user.role);
    Ok(Some(Auth {
        user,
        credential: Credential::Central(session.who.session_id),
        app: None,
    }))
}

/// The central settings of `config`, in central mode.
#[must_use]
pub fn settings(config: &Config) -> Option<&CentralAuth> {
    match &config.auth_mode {
        AuthMode::Central(central) => Some(central),
        AuthMode::Local => None,
    }
}

/// `Set-Cookie` for the active profile; `None` ends the cookie.
#[must_use]
pub fn profile_cookie(config: &Config, profile: Option<Uuid>) -> HeaderValue {
    cookie(
        config,
        PROFILE_COOKIE,
        &profile.map(|id| id.to_string()).unwrap_or_default(),
        profile.is_some(),
    )
}

/// `Set-Cookie` that ends the shared `auth_session` cookie: the same attributes the account
/// service set it with, `Domain` included, and `Max-Age=0`.
///
/// # Errors
///
/// Fails when the configured cookie domain is not a valid header value; config load admits
/// only ASCII letters, digits, `.` and `-`, so this does not happen with a loaded config.
pub fn end_session_cookie(config: &Config, central: &CentralAuth) -> Result<HeaderValue, AppError> {
    let secure = if config.secure_cookies {
        "; Secure"
    } else {
        ""
    };
    HeaderValue::from_str(&format!(
        "{SESSION_COOKIE}=; Domain={}; Path=/; Max-Age=0; HttpOnly; SameSite=Lax{secure}",
        central.cookie_domain
    ))
    .map_err(|err| AppError::Internal(err.into()))
}
