//! The embed pages other sites frame, and the buttons that hand out their code.
//!
//! Each `#[sqlx::test]` gets a fresh database; `DATABASE_URL` must point at a running Postgres.
//! Run `topcoat asset bundle --package tuita` first (or point `TUITA_TEST_ASSETS` at a bundle).

mod common;

use axum::http::{Method, StatusCode};
use common::{Browser, app};
use serde_json::{Value, json};
use sqlx::PgPool;

/// Creates a post as the signed-in `who` and returns its id.
async fn post(who: &mut Browser, text: &str) -> String {
    let reply = who
        .request(
            Method::POST,
            "/api/v1/posts",
            Some(json!({"text": text, "cw": "", "sensitive": false, "mediaIds": []})),
        )
        .await;
    assert_eq!(reply.status, StatusCode::OK, "post: {}", reply.body);
    let made: Value = serde_json::from_str(&reply.body).expect("post json");
    made["id"].as_str().expect("post id").to_owned()
}

#[sqlx::test(migrations = "../tuita-server/migrations")]
async fn a_guest_gets_each_embed_bare_and_frameable(db: PgPool) {
    let router = app(db);
    let mut ada = Browser::new(&router);
    ada.signup("ada").await;
    let id = post(&mut ada, "hello from the embed").await;
    let mut guest = Browser::new(&router);

    for (path, kind) in [
        ("/embed/@ada".to_owned(), "card"),
        ("/embed/@ada/posts".to_owned(), "posts"),
        ("/embed/@ada/full".to_owned(), "full"),
        (format!("/embed/@ada/{id}"), "post"),
    ] {
        let reply = guest.get(&path).await;
        assert_eq!(reply.status, StatusCode::OK, "{path}: {}", reply.body);
        assert_eq!(reply.header("x-frame-options"), "", "{path}");
        assert!(
            reply
                .header("content-security-policy")
                .contains("frame-ancestors *;"),
            "{path}"
        );
        let html = &reply.body;
        assert!(html.contains(r#"data-c="embed-frame""#), "{path}: {html}");
        assert!(html.contains(&format!(r#"data-kind="{kind}""#)), "{path}");
        assert!(html.contains(r#"data-ink="bone""#), "{path}");
        assert!(html.contains("Name of ada"), "{path}");
        assert!(!html.contains(r#"id="main""#), "no app shell on {path}");
    }

    let listed = guest.get("/embed/@ada/posts").await.body;
    assert!(listed.contains("hello from the embed"), "{listed}");
    let single = guest.get(&format!("/embed/@ada/{id}")).await.body;
    assert!(single.contains("hello from the embed"), "{single}");
    assert!(!single.contains(r#"data-c="post-actions""#), "{single}");
    let full = guest.get("/embed/@ada/full").await.body;
    assert!(full.contains(r#"class="banner""#), "{full}");
    assert!(full.contains("Joined"), "{full}");
    assert!(full.contains("1 post"), "{full}");
}

#[sqlx::test(migrations = "../tuita-server/migrations")]
async fn a_member_gets_no_shell_and_no_member_globals_in_an_embed(db: PgPool) {
    let router = app(db);
    let mut ada = Browser::new(&router);
    ada.signup("ada").await;

    let html = ada.get("/embed/@ada").await.body;
    assert!(!html.contains(r#"id="main""#), "{html}");
    assert!(!html.contains(r#"data-island="stream""#), "{html}");
    assert!(!html.contains(r#"id="compose""#), "{html}");
    assert!(!html.contains(r#"id="embed-code""#), "{html}");
}

#[sqlx::test(migrations = "../tuita-server/migrations")]
async fn the_list_size_comes_from_the_query_and_the_theme_is_left_to_boot_js(db: PgPool) {
    let router = app(db);
    let mut ada = Browser::new(&router);
    ada.signup("ada").await;
    post(&mut ada, "first of three").await;
    post(&mut ada, "second of three").await;
    post(&mut ada, "third of three").await;
    let mut guest = Browser::new(&router);

    // `boot.js` puts `?theme=` on the document; the page itself renders the same either way.
    let light = guest.get("/embed/@ada?theme=light").await;
    assert_eq!(light.status, StatusCode::OK);
    assert!(!light.body.contains("data-theme="), "{}", light.body);

    let two = guest.get("/embed/@ada/posts?limit=2").await.body;
    assert_eq!(two.matches(r#"data-c="embed-post""#).count(), 2, "{two}");
    assert!(two.contains("third of three") && !two.contains("first of three"));
}

#[sqlx::test(migrations = "../tuita-server/migrations")]
async fn missing_accounts_and_posts_by_someone_else_are_not_found(db: PgPool) {
    let router = app(db);
    let mut ada = Browser::new(&router);
    ada.signup("ada").await;
    let id = post(&mut ada, "ada's words").await;
    let mut bob = Browser::new(&router);
    bob.signup("bob").await;
    let mut guest = Browser::new(&router);

    assert_eq!(
        guest.get("/embed/@ghost").await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        guest.get("/embed/@ghost/posts").await.status,
        StatusCode::NOT_FOUND
    );
    let wrong = guest.get(&format!("/embed/@bob/{id}")).await;
    assert_eq!(wrong.status, StatusCode::NOT_FOUND);
    assert!(!wrong.body.contains("ada's words"), "{}", wrong.body);
    assert_eq!(
        guest.get("/embed/@ada/not-a-post").await.status,
        StatusCode::NOT_FOUND
    );
}

#[sqlx::test(migrations = "../tuita-server/migrations")]
async fn members_find_the_embed_code_on_posts_and_profiles(db: PgPool) {
    let router = app(db);
    let mut ada = Browser::new(&router);
    ada.signup("ada").await;
    let id = post(&mut ada, "embed me").await;

    let own = ada.get("/@ada").await.body;
    assert!(own.contains(r#"id="embed-code""#), "the dialog: {own}");
    assert!(
        own.contains(r#"data-embed-path="/embed/@ada""#) && own.contains("data-embed-profile"),
        "the profile button: {own}"
    );
    assert!(
        own.contains(&format!(r#"data-embed-path="/embed/@ada/{id}""#)),
        "the post menu entry: {own}"
    );

    let mut bob = Browser::new(&router);
    bob.signup("bob").await;
    let theirs = bob.get("/@ada").await.body;
    assert!(
        theirs.contains(r#"data-embed-path="/embed/@ada""#),
        "the profile menu entry: {theirs}"
    );
}

#[sqlx::test(migrations = "../tuita-server/migrations")]
async fn the_host_script_has_a_fixed_url(db: PgPool) {
    let mut guest = Browser::new(&app(db));
    let reply = guest.get("/embed.js").await;
    assert_eq!(reply.status, StatusCode::OK);
    assert!(
        reply.header("content-type").starts_with("text/javascript"),
        "{}",
        reply.header("content-type")
    );
    assert_eq!(reply.header("cache-control"), "public, max-age=3600");
    assert!(reply.body.contains("tuita:embed-size"), "{}", reply.body);
}
