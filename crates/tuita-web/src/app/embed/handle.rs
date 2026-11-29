//! `/embed/@{handle}`: the profile card embed. The other embeds of the account live below it:
//! `posts`, `full` and `{post_id}`.

mod full;
mod post_id;
mod posts;

use topcoat::{
    Result,
    context::{Cx, memoize},
    metadata::Metadata,
    router::{module_param, page},
    view::{View, view},
};
use tuita_server::dto::{PostDto, UserDto};

use crate::{
    api::{self, enc},
    embed::{ProfileKind, embed_profile::embed_profile},
    fmt::handle_of,
    l10n::{strip_isolates, t},
    paths::Handle,
    session,
};

module_param!(pub(crate) handle: Handle else not_found);

/// `GET /embed/users/<handle>`, once per request. An unknown, remote or suspended account is the
/// API's 404, which the error page turns into the not-found page.
#[memoize(as_ref)]
pub(crate) async fn profile(cx: &Cx) -> Result<UserDto> {
    let acct = handle(cx)?.acct();
    Ok(api::get::<UserDto>(cx, &format!("/embed/users/{}", enc(acct))).await?)
}

/// The document title of the profile embeds: `Name (@handle) · tuita`.
pub(crate) async fn title(cx: &Cx) -> Result<Metadata> {
    let app = t!(app_name).resolve(cx).into_owned();
    let Ok(user) = profile(cx).await else {
        return Ok(Metadata::new().title(app));
    };
    let handle = strip_isolates(&handle_of(&user.handle, None));
    Ok(Metadata::new().title(format!("{} ({handle}) · {app}", user.display_name)))
}

/// The profile embed `kind` of the page's account, with `posts` for the list.
pub(crate) async fn draw(cx: &Cx, kind: ProfileKind, posts: Vec<PostDto>) -> Result<impl View> {
    let user = profile(cx).await?;
    let instance = session::instance(cx).await?.name.clone();
    Ok(view! {
        embed_profile(user: user, kind: kind, instance: &instance, posts: &posts)
    })
}

#[page(with(Metadata::from_fn(async |cx| title(cx).await)))]
async fn embed_card_page(cx: &Cx) -> Result<impl View> {
    draw(cx, ProfileKind::Card, Vec::new()).await
}
