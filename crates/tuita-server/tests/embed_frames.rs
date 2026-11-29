//! Iframe embeds: the anonymous reads under `/api/v1/embed` and the headers that let other sites
//! frame `/embed/...` and nothing else.
#![allow(missing_docs)]

mod common;

use axum::body::Body;
use axum::http::{Method, StatusCode};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use common::app;

fn id_of(post: &Value) -> String {
    post["id"].as_str().expect("post id").to_owned()
}

async fn exec(db: &PgPool, sql: &str, arg: &str) {
    sqlx::query(sqlx::AssertSqlSafe(sql.to_owned()))
        .bind(arg.to_owned())
        .execute(db)
        .await
        .expect("update");
}

/// The ids of a list answer, in order.
fn ids(page: &Value) -> Vec<String> {
    page["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(id_of)
        .collect()
}

#[sqlx::test(migrations = "./migrations")]
async fn only_embed_pages_may_be_framed(db: PgPool) {
    let app = app(db);
    let mut guest = app.browser();

    for path in ["/embed/@ada", "/embed/@ada/posts", "/embed/@ada/0190"] {
        let reply = guest.send_raw(Method::GET, path, &[], Body::empty()).await;
        assert_eq!(reply.header("x-frame-options"), "", "{path}");
        let csp = reply.header("content-security-policy");
        assert!(csp.contains("frame-ancestors *;"), "{path}: {csp}");
        assert!(
            csp.contains("script-src 'self' 'unsafe-eval'"),
            "{path}: {csp}"
        );
    }

    for path in ["/@ada", "/embed", "/embedded/x", "/api/v1/embed/users/ada"] {
        let reply = guest.send_raw(Method::GET, path, &[], Body::empty()).await;
        assert_eq!(reply.header("x-frame-options"), "DENY", "{path}");
        assert!(
            reply
                .header("content-security-policy")
                .contains("frame-ancestors 'none'"),
            "{path}"
        );
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn a_profile_card_needs_no_sign_in_and_shows_no_relation(db: PgPool) {
    let app = app(db.clone());
    let mut ada = app.person(&db, "ada").await;
    let mut bob = app.person(&db, "bob").await;
    bob.browser.post_empty("/users/ada/follow").await.ok();
    ada.browser.post_empty("/users/bob/follow").await.ok();

    let card = app.browser().get("/embed/users/ada").await.ok();
    assert_eq!(card["handle"], "ada");
    assert_eq!(card["counts"]["followers"], 1);
    assert_eq!(card["counts"]["following"], 1);

    // A signed-in request gets the stranger's view too.
    let seen_by_bob = bob.browser.get("/embed/users/ada").await.ok();
    assert_eq!(seen_by_bob["relation"]["following"], false);
    assert_eq!(seen_by_bob["relation"]["followsYou"], false);
    assert_eq!(seen_by_bob, card);
}

#[sqlx::test(migrations = "./migrations")]
async fn missing_suspended_and_remote_accounts_are_not_found(db: PgPool) {
    let app = app(db.clone());
    app.person(&db, "ada").await;
    let mut guest = app.browser();

    guest
        .get("/embed/users/ghost")
        .await
        .err(StatusCode::NOT_FOUND, "User not found.");
    guest
        .get("/embed/users/ada@remote.example")
        .await
        .err(StatusCode::NOT_FOUND, "User not found.");
    guest
        .get("/embed/users/tuita")
        .await
        .err(StatusCode::NOT_FOUND, "User not found.");

    exec(
        &db,
        "update users set suspended_at = now() where handle = $1",
        "ada",
    )
    .await;
    guest
        .get("/embed/users/ada")
        .await
        .err(StatusCode::NOT_FOUND, "User not found.");
    guest
        .get("/embed/users/ada/posts")
        .await
        .err(StatusCode::NOT_FOUND, "User not found.");
}

#[sqlx::test(migrations = "./migrations")]
async fn the_list_holds_the_newest_public_top_level_posts_pinned_first(db: PgPool) {
    let app = app(db.clone());
    let mut ada = app.person(&db, "ada").await;
    let mut written = Vec::new();
    for n in 0..7 {
        written.push(id_of(&ada.browser.post_text(&format!("post {n}")).await));
    }
    let reply = ada
        .browser
        .post(
            "/posts",
            serde_json::json!({"text": "a reply", "replyTo": written[6]}),
        )
        .await
        .ok();
    exec(
        &db,
        "update posts set visibility = 'followers' where id = $1::uuid",
        &written[5],
    )
    .await;
    ada.browser
        .post_empty(&format!("/posts/{}/pin", written[0]))
        .await
        .ok();
    let mut guest = app.browser();

    let page = guest.get("/embed/users/ada/posts").await.ok();
    assert_eq!(
        ids(&page),
        vec![
            written[0].clone(),
            written[6].clone(),
            written[4].clone(),
            written[3].clone(),
            written[2].clone(),
        ],
        "pinned first, then the newest, without the reply or the followers-only post"
    );
    assert_eq!(page["items"][0]["pinned"], true);
    assert!(page["next"].is_null());
    assert!(!ids(&page).contains(&id_of(&reply)));

    let two = guest.get("/embed/users/ada/posts?limit=2").await.ok();
    assert_eq!(ids(&two), vec![written[0].clone(), written[6].clone()]);
    let capped = guest.get("/embed/users/ada/posts?limit=500").await.ok();
    assert_eq!(ids(&capped).len(), 6, "every public top-level post");
}

#[sqlx::test(migrations = "./migrations")]
async fn one_post_is_shown_only_while_it_is_public(db: PgPool) {
    let app = app(db.clone());
    let mut ada = app.person(&db, "ada").await;
    let post = id_of(&ada.browser.post_text("hello from ada").await);
    let mut guest = app.browser();

    let shown = guest.get(&format!("/embed/posts/{post}")).await.ok();
    assert_eq!(shown["text"], "hello from ada");
    assert_eq!(shown["author"]["handle"], "ada");

    for hidden in ["unlisted", "followers", "direct"] {
        exec(
            &db,
            &format!("update posts set visibility = '{hidden}' where id = $1::uuid"),
            &post,
        )
        .await;
        guest
            .get(&format!("/embed/posts/{post}"))
            .await
            .err(StatusCode::NOT_FOUND, "Post not found.");
    }
    exec(
        &db,
        "update posts set visibility = 'public' where id = $1::uuid",
        &post,
    )
    .await;
    exec(
        &db,
        "update posts set deleted_at = now() where id = $1::uuid",
        &post,
    )
    .await;
    guest
        .get(&format!("/embed/posts/{post}"))
        .await
        .err(StatusCode::NOT_FOUND, "Post not found.");

    guest
        .get(&format!("/embed/posts/{}", Uuid::now_v7()))
        .await
        .err(StatusCode::NOT_FOUND, "Post not found.");
    guest
        .get("/embed/posts/not-a-uuid")
        .await
        .err(StatusCode::NOT_FOUND, "Post not found.");
}
