//! The reads behind the embed pages (`/embed/...` in the web client), which other sites put in an
//! `<iframe>`: a local account's card, its latest public posts and one public post.
//!
//! They answer without a sign-in and ignore any credential the request carries, so an embed shows
//! what a stranger may see and never a viewer's relations. Only local accounts that are neither
//! suspended nor deleted are found, and only `public` posts are returned: an unlisted or
//! followers-only post never ends up on someone else's page.

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use uuid::Uuid;

use crate::auth::ApiQuery;
use crate::cursor::{Limit, PageQuery};
use crate::db::{graph, posts, users};
use crate::dto::{Page, PostDto, ProfileTab, UserDto, Visibility};
use crate::error::AppError;
use crate::state::AppState;

/// Posts in an embedded list when the request names no `limit`.
pub const DEFAULT_POSTS: u32 = 5;
/// The most posts an embedded list holds.
pub const MAX_POSTS: u32 = 20;

/// The viewer of every embed read. No account has the nil id, so the loaders treat it as a
/// stranger who follows, blocks, mutes and is mentioned by nobody.
const NOBODY: Uuid = Uuid::nil();

pub(super) fn router() -> Router<AppState> {
    Router::new()
        .route("/embed/users/{handle}", get(user))
        .route("/embed/users/{handle}/posts", get(user_posts))
        .route("/embed/posts/{id}", get(post))
}

#[derive(Deserialize)]
struct PostsQuery {
    limit: Option<u32>,
}

/// How many posts a list shows: `limit` clamped to 1..=[`MAX_POSTS`], [`DEFAULT_POSTS`] without one.
fn posts_limit(raw: Option<u32>) -> u32 {
    raw.unwrap_or(DEFAULT_POSTS).clamp(1, MAX_POSTS)
}

/// `GET /embed/users/{handle}`: the profile card of a local account, with an empty relation.
async fn user(
    State(state): State<AppState>,
    Path(handle): Path<String>,
) -> Result<Json<UserDto>, AppError> {
    let row = users::find_local(state.db(), &handle, false).await?;
    Ok(Json(users::dto(state.db(), NOBODY, &row).await?))
}

/// `GET /embed/users/{handle}/posts?limit=`: the newest top-level posts and reposts of a local
/// account, the pinned post first, public ones only. One page, never a `next`; a list can hold
/// fewer than `limit` posts when some of the newest are not public.
async fn user_posts(
    State(state): State<AppState>,
    Path(handle): Path<String>,
    ApiQuery(query): ApiQuery<PostsQuery>,
) -> Result<Json<Page<PostDto>>, AppError> {
    let row = users::find_local(state.db(), &handle, false).await?;
    let size = posts_limit(query.limit);
    let paging = PageQuery {
        before: None,
        limit: Some(size),
    };
    let page = graph::profile_posts(
        state.db(),
        NOBODY,
        &row,
        ProfileTab::Posts,
        None,
        &paging,
        Limit::new(Some(size))?,
    )
    .await?;
    let items = page
        .items
        .into_iter()
        .filter(|post| post.visibility == Visibility::Public)
        .take(usize::try_from(size).unwrap_or(usize::MAX))
        .collect();
    Ok(Json(Page { items, next: None }))
}

/// `GET /embed/posts/{id}`: a public post by a local account.
async fn post(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<PostDto>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::Missing("Post not found."))?;
    posts::load_one(state.db(), NOBODY, id, None)
        .await?
        .filter(|post| post.visibility == Visibility::Public && post.author.domain.is_none())
        .map(Json)
        .ok_or(AppError::Missing("Post not found."))
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn a_list_holds_one_to_twenty_posts_and_five_by_default() {
        assert_eq!(posts_limit(None), DEFAULT_POSTS);
        assert_eq!(posts_limit(Some(0)), 1);
        assert_eq!(posts_limit(Some(3)), 3);
        assert_eq!(posts_limit(Some(500)), MAX_POSTS);
    }
}
