//! `/embed/@{handle}/full`: the whole top of the profile: banner, bio, facts and counts.

use topcoat::{Result, context::Cx, metadata::Metadata, router::page, view::View};

use super::{draw, title};
use crate::embed::ProfileKind;

#[page(with(Metadata::from_fn(async |cx| title(cx).await)))]
async fn embed_full_page(cx: &Cx) -> Result<impl View> {
    draw(cx, ProfileKind::Full, Vec::new()).await
}
