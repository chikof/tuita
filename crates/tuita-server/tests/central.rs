//! Central auth mode: sessions come from the account service (a stub here), profiles and roles
//! hang off the central account, and the local sign-in routes are not mounted.

mod common;

use axum::http::StatusCode;
use common::{central_app, session_token};
use serde_json::json;
use sqlx::PgPool;
use tuita_server::admin::{self, Action};

const ANA: i64 = 1_234_567_890_123_456_789;

async fn make_profile(browser: &mut common::Browser, handle: &str) -> serde_json::Value {
    browser
        .post(
            "/profiles",
            json!({ "handle": handle, "displayName": format!("Name of {handle}") }),
        )
        .await
        .ok()
}

#[sqlx::test(migrations = "./migrations")]
async fn a_session_without_profiles_is_signed_out_until_one_is_made(db: PgPool) {
    let (app, auth) = central_app(db.clone()).await;
    let token = session_token("ana");
    auth.session(&token, ANA, &[], &[]);
    let mut browser = app.browser();
    browser.central_session(&token);

    assert_eq!(browser.get("/me").await.ok(), json!({ "user": null }));
    assert_eq!(browser.get("/profiles").await.ok(), json!({ "items": [] }));

    let made = make_profile(&mut browser, "ana_one").await;
    assert_eq!(made["user"]["user"]["handle"], "ana_one");
    assert!(
        browser.cookie("tuita_profile").is_some(),
        "the new profile becomes the active one"
    );
    assert_eq!(
        browser.get("/me").await.ok()["user"]["user"]["handle"],
        "ana_one"
    );
    let linked: i64 =
        sqlx::query_scalar("select auth_account_id from users where handle = 'ana_one'")
            .fetch_one(&db)
            .await
            .expect("profile row");
    assert_eq!(linked, ANA);
}

#[sqlx::test(migrations = "./migrations")]
async fn an_account_holds_five_profiles_and_switches_between_them(db: PgPool) {
    let (app, auth) = central_app(db).await;
    let token = session_token("ana");
    auth.session(&token, ANA, &[], &[]);
    let mut browser = app.browser();
    browser.central_session(&token);

    let first = make_profile(&mut browser, "pro_one").await["user"]["user"]["id"]
        .as_str()
        .expect("id")
        .to_owned();
    for handle in ["pro_two", "pro_three", "pro_four", "pro_five"] {
        make_profile(&mut browser, handle).await;
    }
    browser
        .post(
            "/profiles",
            json!({ "handle": "pro_six", "displayName": "Six" }),
        )
        .await
        .err(StatusCode::BAD_REQUEST, "You can have up to 5 profiles.");

    let listed = browser.get("/profiles").await.ok();
    assert_eq!(listed["items"].as_array().expect("items").len(), 5);
    assert_eq!(listed["items"][0]["handle"], "pro_one", "oldest first");

    assert_eq!(
        browser.get("/me").await.ok()["user"]["user"]["handle"],
        "pro_five",
        "the newest profile is active"
    );
    browser
        .post("/profiles/switch", json!({ "id": first }))
        .await
        .ok();
    assert_eq!(
        browser.get("/me").await.ok()["user"]["user"]["handle"],
        "pro_one"
    );
    browser
        .post(
            "/profiles/switch",
            json!({ "id": "00000000-0000-7000-8000-000000000000" }),
        )
        .await
        .err(StatusCode::NOT_FOUND, "That profile isn\u{2019}t yours.");
}

#[sqlx::test(migrations = "./migrations")]
async fn central_roles_decide_staff_access_without_touching_the_row(db: PgPool) {
    let (app, auth) = central_app(db.clone()).await;
    let (admin_token, user_token) = (session_token("admin"), session_token("plain"));
    auth.session(&admin_token, ANA, &[], &["admin"]);
    auth.session(&user_token, ANA + 10, &[], &[]);

    let mut admin = app.browser();
    admin.central_session(&admin_token);
    make_profile(&mut admin, "the_admin").await;
    assert_eq!(admin.get("/me").await.ok()["user"]["role"], "admin");
    admin.get("/admin/stats").await.ok();
    let stored: String = sqlx::query_scalar("select role from users where handle = 'the_admin'")
        .fetch_one(&db)
        .await
        .expect("row");
    assert_eq!(stored, "user", "the role is never written");

    let mut plain = app.browser();
    plain.central_session(&user_token);
    make_profile(&mut plain, "the_user").await;
    plain
        .get("/admin/stats")
        .await
        .err(StatusCode::FORBIDDEN, "staff only");

    auth.session(&session_token("mod"), ANA + 20, &[], &["moderator"]);
    let mut moderator = app.browser();
    moderator.central_session(&session_token("mod"));
    make_profile(&mut moderator, "the_mod").await;
    assert_eq!(moderator.get("/me").await.ok()["user"]["role"], "moderator");
}

#[sqlx::test(migrations = "./migrations")]
async fn roles_cannot_be_changed_here(db: PgPool) {
    let (app, auth) = central_app(db).await;
    let token = session_token("admin");
    auth.session(&token, ANA, &[], &["admin"]);
    let mut admin = app.browser();
    admin.central_session(&token);
    make_profile(&mut admin, "the_admin").await;

    admin
        .patch("/admin/users/x", json!({ "role": "admin" }))
        .await
        .err(
            StatusCode::CONFLICT,
            "Roles are managed in the account panel.",
        );
    for action in [Action::Promote, Action::Moderator, Action::Demote] {
        let err = admin::check_mode(app.state.config(), action).expect_err("central refuses");
        assert_eq!(err.to_string(), "Roles are managed in the account panel.");
    }
    admin::check_mode(app.state.config(), Action::Suspend).expect("other commands pass");
}

#[sqlx::test(migrations = "./migrations")]
async fn the_local_sign_in_routes_are_not_mounted(db: PgPool) {
    let (app, auth) = central_app(db).await;
    let token = session_token("ana");
    auth.session(&token, ANA, &[], &[]);
    let mut browser = app.browser();
    browser.central_session(&token);
    make_profile(&mut browser, "ana_one").await;

    for (path, body) in [
        ("/auth/signup", Some(json!({}))),
        ("/auth/login", Some(json!({}))),
        ("/me/password", Some(json!({}))),
        ("/accounts", None),
        ("/me/sessions", None),
        ("/passkeys", None),
        ("/auth/passkey/options", Some(json!({}))),
    ] {
        let reply = match body {
            Some(body) => browser.post(path, body).await,
            None => browser.get(path).await,
        };
        reply.err(StatusCode::NOT_FOUND, "not found");
    }
    // The Mastodon route `/accounts/{id}` owns this path, so a POST is refused as the wrong method.
    browser
        .post("/accounts/switch", json!({ "id": "x" }))
        .await
        .err(StatusCode::METHOD_NOT_ALLOWED, "method not allowed");
}

#[sqlx::test(migrations = "./migrations")]
async fn tuita_bearer_tokens_keep_working(db: PgPool) {
    let (app, auth) = central_app(db).await;
    let token = session_token("ana");
    auth.session(&token, ANA, &[], &[]);
    let mut browser = app.browser();
    browser.central_session(&token);
    make_profile(&mut browser, "ana_one").await;
    let created = browser
        .post("/tokens", json!({ "name": "script", "scopes": ["read"] }))
        .await
        .ok();
    let secret = created["token"].as_str().expect("secret");

    let mut script = app.browser();
    script.origin = None;
    script
        .headers
        .push(("authorization".to_owned(), format!("Bearer {secret}")));
    assert_eq!(
        script.get("/me").await.ok()["user"]["user"]["handle"],
        "ana_one"
    );
    assert_eq!(
        auth.introspections(),
        1,
        "a bearer never asks the account service"
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn logout_revokes_the_central_session_and_ends_the_cookies(db: PgPool) {
    let (app, auth) = central_app(db).await;
    let token = session_token("ana");
    auth.session(&token, ANA, &[], &[]);
    let mut browser = app.browser();
    browser.central_session(&token);
    make_profile(&mut browser, "ana_one").await;
    browser.get("/me").await.ok();

    let reply = browser.post_empty("/auth/logout").await;
    reply.ok();
    assert_eq!(auth.revoked(), std::slice::from_ref(&token));
    let cookies: Vec<&str> = reply
        .headers
        .get_all("set-cookie")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .collect();
    assert!(
        cookies.iter().any(|line| line.starts_with(
            "auth_session=; Domain=social.example; Path=/; Max-Age=0; HttpOnly; SameSite=Lax"
        )),
        "{cookies:?}"
    );
    assert!(
        cookies
            .iter()
            .any(|line| line.starts_with("tuita_profile=;") && line.contains("Max-Age=0")),
        "{cookies:?}"
    );
    // The cached answer is gone too: the session is not honoured for the next 30 s.
    browser.central_session(&token);
    assert_eq!(browser.get("/me").await.ok(), json!({ "user": null }));
}

#[sqlx::test(migrations = "./migrations")]
async fn an_unreachable_account_service_is_503_not_signed_out(db: PgPool) {
    let (app, auth) = central_app(db).await;
    let token = session_token("ana");
    auth.session(&token, ANA, &[], &[]);
    auth.fail(true);
    let mut browser = app.browser();
    browser.central_session(&token);
    browser.get("/me").await.err(
        StatusCode::SERVICE_UNAVAILABLE,
        "The account service is not reachable. Try again in a moment.",
    );
    auth.fail(false);
    assert_eq!(browser.get("/me").await.ok(), json!({ "user": null }));
}

#[sqlx::test(migrations = "./migrations")]
async fn answers_are_cached_and_an_unknown_session_is_signed_out(db: PgPool) {
    let (app, auth) = central_app(db).await;
    let token = session_token("ana");
    auth.session(&token, ANA, &[], &[]);
    let mut browser = app.browser();
    browser.central_session(&token);
    make_profile(&mut browser, "ana_one").await;
    let before = auth.introspections();
    for _ in 0..3 {
        browser.get("/me").await.ok();
    }
    assert_eq!(auth.introspections(), before, "the 30 s cache answers");

    let mut stranger = app.browser();
    stranger.central_session(&session_token("nobody"));
    assert_eq!(stranger.get("/me").await.ok(), json!({ "user": null }));
    stranger
        .get("/profiles")
        .await
        .err(StatusCode::UNAUTHORIZED, "sign in required");
}

#[sqlx::test(migrations = "./migrations")]
async fn profiles_of_a_merged_account_move_to_the_surviving_one(db: PgPool) {
    let (app, auth) = central_app(db.clone()).await;
    let old = ANA;
    let merged = ANA + 100;
    let old_token = session_token("old");
    auth.session(&old_token, old, &[], &[]);
    let mut before = app.browser();
    before.central_session(&old_token);
    make_profile(&mut before, "old_one").await;
    make_profile(&mut before, "old_two").await;

    let new_token = session_token("new");
    auth.session(&new_token, merged, &[old], &[]);
    let mut after = app.browser();
    after.central_session(&new_token);
    assert_eq!(
        after.get("/profiles").await.ok()["items"]
            .as_array()
            .expect("items")
            .len(),
        2
    );
    let owners: Vec<i64> = sqlx::query_scalar(
        "select distinct auth_account_id from users where auth_account_id is not null",
    )
    .fetch_all(&db)
    .await
    .expect("owners");
    assert_eq!(
        owners,
        [merged],
        "every alias row is rewritten to the new id"
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn cookies_need_the_origin_like_local_sessions(db: PgPool) {
    let (app, auth) = central_app(db).await;
    let token = session_token("ana");
    auth.session(&token, ANA, &[], &[]);
    let mut browser = app.browser();
    browser.central_session(&token);
    browser.origin = Some("https://evil.example".to_owned());
    browser
        .post(
            "/profiles",
            json!({ "handle": "ana_one", "displayName": "Ana" }),
        )
        .await
        .err(StatusCode::FORBIDDEN, "bad origin");
}

#[sqlx::test(migrations = "./migrations")]
async fn deleting_a_profile_needs_no_password_and_keeps_the_account_signed_in(db: PgPool) {
    let (app, auth) = central_app(db.clone()).await;
    let token = session_token("ana");
    auth.session(&token, ANA, &[], &[]);
    let mut browser = app.browser();
    browser.central_session(&token);
    make_profile(&mut browser, "ana_one").await;

    let reply = browser
        .send(
            axum::http::Method::DELETE,
            "/me",
            Some(json!({ "password": "" })),
        )
        .await;
    reply.ok();
    assert!(
        reply
            .set_cookies()
            .iter()
            .all(|(name, _)| name != "auth_session"),
        "the central session is not touched"
    );
    assert_eq!(browser.get("/profiles").await.ok(), json!({ "items": [] }));
}

#[sqlx::test(migrations = "./migrations")]
async fn the_instance_says_where_accounts_come_from(db: PgPool) {
    let (central, auth) = central_app(db.clone()).await;
    let reply = central.browser().get("/instance").await.ok();
    assert_eq!(reply["authMode"], "central");
    assert_eq!(reply["authUrl"], auth.url.as_str());
    assert_eq!(reply["registrationsOpen"], true);

    let local = common::app(db);
    let reply = local.browser().get("/instance").await.ok();
    assert_eq!(reply["authMode"], "local");
    assert_eq!(reply["authUrl"], serde_json::Value::Null);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_central_profile_never_becomes_the_bootstrap_admin(db: PgPool) {
    let (app, auth) = central_app(db.clone()).await;
    let token = session_token("ana");
    auth.session(&token, ANA, &[], &[]);
    let mut browser = app.browser();
    browser.central_session(&token);
    make_profile(&mut browser, "ana_one").await;
    let role: String = sqlx::query_scalar("select role from users where handle = 'ana_one'")
        .fetch_one(&db)
        .await
        .expect("row");
    assert_eq!(role, "user");
}
