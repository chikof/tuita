//! Iframe embeds: the pages other sites put in an `<iframe>` and the dialog that hands out the code.
//!
//! | Page | Shows |
//! |---|---|
//! | `/embed/@{handle}/{post}` | one public post |
//! | `/embed/@{handle}` | the profile card: picture, name, handle, bio |
//! | `/embed/@{handle}/posts` | the card and the newest public posts (`?limit=`, 1 to 20, 5 by default) |
//! | `/embed/@{handle}/full` | the whole profile top: banner, bio, location, website, join date, counts |
//!
//! Every page takes `?theme=light|dark`, which `boot.js` applies to the document before the first
//! paint (without it the embed follows the reader's system), and is drawn in the author's ink: the
//! root carries `data-ink` and nothing else of the theme, so the ink rules of `tokens.css` resolve
//! against the document's theme as on any page. The pages read the anonymous `/api/v1/embed/...` routes, so they look
//! the same for everyone and carry no action that needs a sign-in. `tuita-server` lets any site
//! frame the paths below [`tuita_server::EMBED_PREFIX`] and no others.
//!
//! In the frame, `embed.js` reports the card's height to the host page and opens links in a new
//! tab; the host page's copy of `/embed.js` (a fixed-URL file, [`crate::static_files`]) sets the
//! iframe's height from it. [`embed_dialog::embed_dialog`] builds the code for a post or a profile.

pub(crate) mod embed_dialog;
pub(crate) mod embed_frame;
pub(crate) mod embed_post;
pub(crate) mod embed_profile;

use topcoat::router::query_params;

/// Whether `path` is an embed page: no shell, no member globals, frameable.
#[must_use]
pub(crate) fn is_embed(path: &str) -> bool {
    path.starts_with(tuita_server::EMBED_PREFIX)
}

/// The query `/embed/@{handle}/posts` reads. `?theme=` is `boot.js`'s, on every embed page.
#[query_params(error = bad_request)]
pub(crate) struct PostsQuery {
    /// How many posts the list shows.
    pub(crate) limit: Option<u32>,
}

/// Which profile embed a page draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ProfileKind {
    /// Picture, name, handle and bio.
    Card,
    /// The card and the newest public posts.
    Posts,
    /// Banner, picture, name, bio, facts and counts.
    Full,
}

impl ProfileKind {
    /// The `data-kind` of the embed's root.
    #[must_use]
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Card => "card",
            Self::Posts => "posts",
            Self::Full => "full",
        }
    }
}

/// The embed page of a post: `/embed/@{handle}/{post}`.
#[must_use]
pub(crate) fn post_path(handle: &str, post: &str) -> String {
    format!("/embed/@{handle}/{post}")
}

/// The embed page of a local profile: `/embed/@{handle}`; the layouts add `/posts` or `/full`.
#[must_use]
pub(crate) fn profile_path(handle: &str) -> String {
    format!("/embed/@{handle}")
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn only_paths_below_the_prefix_are_embeds() {
        assert!(is_embed("/embed/@ada"));
        assert!(is_embed("/embed/@ada/posts"));
        assert!(!is_embed("/embed"));
        assert!(!is_embed("/embedded"));
        assert!(!is_embed("/@ada"));
    }

    #[test]
    fn the_paths_name_the_handle_and_the_post() {
        assert_eq!(post_path("ada", "0190"), "/embed/@ada/0190");
        assert_eq!(profile_path("ada"), "/embed/@ada");
    }
}
