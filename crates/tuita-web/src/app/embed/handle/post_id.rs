//! `/embed/@{handle}/{post_id}`: one public post. A post by another account than the one in the
//! path is the not-found page, as an unknown or non-public one is.

use topcoat::{
    Result,
    context::{Cx, memoize},
    metadata::Metadata,
    router::{StatusCode, module_param, page},
    view::{View, ViewExt, view},
};
use tuita_server::dto::PostDto;

use super::handle;
use crate::{
    api::{self, enc},
    embed::{embed_frame::embed_frame, embed_post::embed_post},
    l10n::{strip_isolates, t},
    post::post_path,
    session,
    ui::not_found::not_found,
};

module_param!(pub(crate) post_id);

/// `GET /embed/posts/{id}`, once per request: the title and the page both read it.
#[memoize(as_ref)]
async fn fetched(cx: &Cx) -> Result<PostDto> {
    Ok(api::get::<PostDto>(cx, &format!("/embed/posts/{}", enc(post_id(cx)))).await?)
}

/// The post of the page, or `None` when the account in the path did not write it.
async fn shown(cx: &Cx) -> Result<Option<&PostDto>> {
    let acct = handle(cx)?.acct();
    let post = fetched(cx).await?;
    Ok(post
        .author
        .handle
        .eq_ignore_ascii_case(acct)
        .then_some(post))
}

/// The document title: `Name: "first 40 characters" · tuita`; the app name alone when there is no
/// post to show.
async fn title(cx: &Cx) -> Result<Metadata> {
    let app = t!(app_name).resolve(cx).into_owned();
    let Ok(Some(post)) = shown(cx).await else {
        return Ok(Metadata::new().title(app));
    };
    let excerpt: String = post.text.chars().take(40).collect();
    let text = strip_isolates(
        &t!(
            thread_doc_title,
            name: post.author.display_name.as_str(),
            text: excerpt.as_str(),
        )
        .resolve(cx),
    );
    Ok(Metadata::new().title(format!("{text} · {app}")))
}

#[page(with(Metadata::from_fn(async |cx| title(cx).await)))]
async fn embed_post_page(cx: &Cx) -> Result<impl View> {
    let Some(post) = shown(cx).await? else {
        return Ok(view! {
            (StatusCode::NOT_FOUND)
            not_found()
        }
        .boxed());
    };
    let instance = session::instance(cx).await?.name.clone();
    let open = strip_isolates(&t!(embed_open_post, instance: instance.as_str()).resolve(cx));
    let href = post_path(&post.author, post.id);
    Ok(view! {
        embed_frame(
            kind: "post",
            ink: post.author.ink.as_str(),
            href: &href,
            open: &open,
            instance: &instance,
            embed_post(post: post)
        )
    }
    .boxed())
}
