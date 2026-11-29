//! `/embed/@{handle}/posts`: the profile card and the newest public posts (`?limit=`, 1 to 20).

use topcoat::{
    Result,
    context::Cx,
    metadata::Metadata,
    router::{page, query_params},
    view::View,
};
use tuita_server::dto::{Page, PostDto};

use super::{draw, handle, title};
use crate::{
    api::{self, enc},
    embed::{PostsQuery, ProfileKind},
};

#[page(with(Metadata::from_fn(async |cx| title(cx).await)))]
async fn embed_posts_page(cx: &Cx) -> Result<impl View> {
    let query = query_params::<PostsQuery>(cx)?;
    let limit = query.limit.map(|n| n.to_string());
    let acct = handle(cx)?.acct();
    let page = api::get::<Page<PostDto>>(
        cx,
        &format!(
            "/embed/users/{}/posts{}",
            enc(acct),
            api::query(&[("limit", limit.as_deref())])
        ),
    )
    .await?;
    draw(cx, ProfileKind::Posts, page.items).await
}
