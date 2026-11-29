//! The card every embed page is drawn in.

use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, component, view},
};

use crate::{
    icons::Icon,
    ui::{brand::brand, icon::icon},
};

/// The root of an embed page: the author's `ink`, the `embed.js` island, then `child` and a foot
/// that links to `href` (the page on this instance) with the text `open`, and to the home page of
/// the instance named `instance`. The theme is the document's (`boot.js` reads `?theme=`).
///
/// `kind` is the root's `data-kind` (`post`, `card`, `posts` or `full`), which the stylesheet
/// sizes by. Every link in the frame opens in a new tab (`embed.js`).
#[component]
pub(crate) async fn embed_frame(
    cx: &Cx,
    kind: &str,
    ink: &str,
    href: &str,
    open: &str,
    instance: &str,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <div
            class="embed"
            data-c="embed-frame"
            data-island="embed"
            data-kind=(kind)
            data-ink=(ink)
        >
            (child)
            <footer class="foot">
                <a class="open" href=(href) target="_blank" rel="noopener">
                    (open)
                    icon(name: Icon::ExternalLink, size: 14)
                </a>
                <a
                    class="home"
                    href="/"
                    target="_blank"
                    rel="noopener"
                    aria-label=(instance)
                >
                    brand(size: 16)
                </a>
            </footer>
        </div>
    })
}

#[cfg(test)]
mod test {
    use topcoat::view::ViewExt;

    use super::*;
    use crate::testing::render;

    #[test]
    fn the_root_carries_the_ink_and_the_island_and_the_foot_links_out() {
        let html = render("en", |cx| {
            view! {
                embed_frame(
                    kind: "card",
                    ink: "amber",
                    href: "/@ada",
                    open: "View profile",
                    instance: "Social",
                    <p>"inside"</p>
                )
            }
            .boxed()
        });
        assert!(html.contains(r#"data-island="embed""#), "{html}");
        assert!(html.contains(r#"data-ink="amber""#), "{html}");
        assert!(html.contains(r#"data-kind="card""#), "{html}");
        assert!(html.contains("<p>inside</p>"), "{html}");
        assert!(html.contains(r#"href="/@ada""#), "{html}");
        assert!(html.contains(r#"target="_blank""#), "{html}");
        assert!(html.contains(r#"aria-label="Social""#), "{html}");
    }

    #[test]
    fn the_theme_is_left_to_the_document() {
        let html = render("en", |cx| {
            view! {
                embed_frame(
                    kind: "post",
                    ink: "bone",
                    href: "/",
                    open: "x",
                    instance: "Social"
                )
            }
            .boxed()
        });
        // A theme on the root would lose to the document's in the ink rules of tokens.css.
        assert!(!html.contains("data-theme"), "{html}");
    }
}
