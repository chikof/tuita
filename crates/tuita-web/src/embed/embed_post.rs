//! A post inside an embed: the whole post on `/embed/@{handle}/{post}`, an entry of the list on
//! `/embed/@{handle}/posts`.
//!
//! Nothing in it needs a sign-in: there is no menu and no action bar, the counts are text, a poll
//! shows its tally and pictures open no viewer. The content warning and the sensitive-media cover
//! still work: `post.js` drives them on any page.

use time::format_description::well_known::Rfc3339;
use topcoat::{
    Result,
    context::Cx,
    view::{View, class, component, view},
};
use tuita_server::dto::PostDto;

use crate::{
    fmt::{acct_of, compact, full_time, handle_of, rel_time},
    icons::Icon,
    l10n::{strip_isolates, t},
    post::{
        content_warning::content_warning,
        link_card::link_card,
        media_grid::media_grid,
        poll::poll_view,
        post_card::shape_of,
        post_path, profile_path,
        quote_card::quote_card,
        rich_text::{around, emote_text, rich_text, user_name},
    },
    ui::{avatar::avatar, icon::icon},
};

/// One count of the foot: the icon, the short number and the full phrase for screen readers.
struct Count {
    glyph: Icon,
    shown: String,
    said: String,
}

/// The replies, reposts (quotes included, as the action bar counts them) and likes of `post`.
fn counts(cx: &Cx, post: &PostDto) -> [Count; 3] {
    let reposts = post.counts.reposts + post.counts.quotes;
    let count = |glyph, n: i32, said: String| Count {
        glyph,
        shown: compact(cx, i64::from(n)),
        said: strip_isolates(&said),
    };
    [
        count(
            Icon::MessageReply,
            post.counts.replies,
            t!(
                embed_replies,
                count: post.counts.replies,
                compact: compact(cx, i64::from(post.counts.replies)),
            )
            .resolve(cx)
            .into_owned(),
        ),
        count(
            Icon::Repeat,
            reposts,
            t!(embed_reposts, count: reposts, compact: compact(cx, i64::from(reposts)))
                .resolve(cx)
                .into_owned(),
        ),
        count(
            Icon::Heart,
            post.counts.likes,
            t!(
                embed_likes,
                count: post.counts.likes,
                compact: compact(cx, i64::from(post.counts.likes)),
            )
            .resolve(cx)
            .into_owned(),
        ),
    ]
}

/// `post` as an embed shows it. `entry` draws it as a list entry: a smaller picture, the time
/// since it was posted, and the repost or pinned line above it.
#[component]
pub(crate) async fn embed_post(
    cx: &Cx,
    post: &PostDto,
    #[default] entry: bool,
) -> Result<impl View> {
    let author = &post.author;
    let acct = acct_of(&author.handle, author.domain.as_deref());
    let handle = handle_of(&author.handle, author.domain.as_deref());
    let path = post_path(author, post.id);
    let profile = profile_path(author);
    let created = post.created_at.format(&Rfc3339).unwrap_or_default();
    let full = full_time(cx, &created);
    let label = strip_isolates(&t!(post_by, name: author.display_name.as_str()).resolve(cx));
    let (reposted_before, reposted_after) =
        around(&t!(post_reposted_by, name: "\u{0}").resolve(cx));
    let reposted_by = post.reposted_by.as_ref().filter(|_| entry);
    let pinned = entry && post.pinned && reposted_by.is_none();
    let replying = post.reply_to.as_ref().map(|reply| match &reply.handle {
        Some(handle) => {
            strip_isolates(&t!(post_replying_to, handle: format!("@{handle}")).resolve(cx))
        }
        None => t!(post_replying_unavailable).resolve(cx).into_owned(),
    });
    let show_body = !post.text.is_empty()
        || !post.media.is_empty()
        || post.poll.is_some()
        || post.card.is_some();
    let size = if entry { 36 } else { 44 };
    let tally = counts(cx, post);

    Ok(view! {
        <article
            class=(class!("embed-post", "entry" if entry))
            data-c="embed-post"
            data-post-id=(post.id.to_string())
            aria-label=(&label)
        >
            if let Some(by) = reposted_by {
                <p class="context">
                    icon(name: Icon::Repeat, size: 14)
                    <a href=(profile_path(by))>
                        (&reposted_before)
                        emote_text(text: &by.display_name, emojis: &by.emojis)
                        (&reposted_after)
                    </a>
                </p>
            } else if pinned {
                <p class="context">
                    icon(name: Icon::Flag, size: 14)
                    (t!(post_pinned))
                </p>
            }
            <header>
                <a class="face" href=(&profile) tabindex="-1" aria-hidden="true">
                    avatar(
                        seed: &author.handle,
                        src: author.avatar_url.as_deref(),
                        alt: "",
                        shape: shape_of(author),
                        ink: author.ink.as_str(),
                        size: size
                    )
                </a>
                <a class="who" href=(&profile)>
                    user_name(
                        name: &author.display_name,
                        verified: author.verified,
                        bot: author.bot,
                        emojis: &author.emojis
                    )
                    <span class="handle" data-acct=(&acct)>(&handle)</span>
                </a>
            </header>
            if let Some(text) = &replying {
                <p class="reply-to">(text)</p>
            }
            if !post.cw.is_empty() {
                content_warning(
                    cw: &post.cw,
                    emojis: &post.emojis,
                    embed_body(post: post)
                )
            } else if show_body {
                embed_body(post: post)
            }
            if let Some(quote) = &post.quote {
                quote_card(quote: quote)
            }
            <footer class="meta">
                <a class="time" href=(&path)>
                    if entry {
                        rel_time(ts: &created)
                    } else {
                        <time datetime=(&created)>(&full)</time>
                    }
                </a>
                <span class="counts">
                    for Count { glyph, shown, said } in tally {
                        <span class="count">
                            icon(name: glyph, size: 14)
                            <span aria-hidden="true">(shown)</span>
                            <span class="sr-only">(said)</span>
                        </span>
                    }
                </span>
            </footer>
        </article>
    })
}

/// The text, pictures or link card, and poll of `post`: what a content warning hides. The poll
/// shows its tally, as it does to the author, because nobody can vote from an embed.
#[component]
async fn embed_body(cx: &Cx, post: &PostDto) -> Result<impl View> {
    Ok(view! {
        <div class="body">
            if !post.text.is_empty() {
                <div class="text">
                    rich_text(
                        segments: &post.rich_text,
                        domain: post.author.domain.as_deref(),
                        emojis: &post.emojis
                    )
                </div>
            }
            if !post.media.is_empty() {
                media_grid(media: &post.media, sensitive: post.sensitive)
            } else if let Some(card) = &post.card {
                link_card(card: card)
            }
            if post.poll.is_some() {
                poll_view(post: post, mine: true)
            }
        </div>
    })
}

#[cfg(test)]
mod test {
    use topcoat::view::ViewExt;

    use super::*;
    use crate::{
        post::testing::{sample_poll, sample_post, sample_user},
        testing::render,
    };

    #[test]
    fn a_post_has_no_menu_no_action_bar_and_its_counts_as_text() {
        let mut post = sample_post();
        post.counts.replies = 1;
        post.counts.reposts = 2;
        post.counts.quotes = 1;
        post.counts.likes = 1200;
        let html = render("en", move |cx| view! { embed_post(post: &post) }.boxed());
        assert!(html.contains(r#"data-c="embed-post""#), "{html}");
        assert!(!html.contains(r#"data-c="post-actions""#), "{html}");
        assert!(!html.contains(r#"role="menu""#), "{html}");
        assert!(html.contains("1 reply"), "{html}");
        assert!(html.contains("3 reposts"), "{html}");
        assert!(html.contains("1.2K likes"), "{html}");
        assert!(html.contains("<time datetime="), "the full date: {html}");
    }

    #[test]
    fn a_poll_shows_its_tally_and_no_vote_buttons() {
        let mut post = sample_post();
        post.poll = Some(sample_poll());
        let html = render("en", move |cx| view! { embed_post(post: &post) }.boxed());
        assert!(html.contains(r#"data-c="poll""#), "{html}");
        assert!(!html.contains(r#"data-act="vote""#), "{html}");
    }

    #[test]
    fn a_list_entry_names_who_reposted_it() {
        let mut post = sample_post();
        let mut by = sample_user("bea");
        by.display_name = "Bea Reposter".to_owned();
        post.reposted_by = Some(by);
        let html = render("en", move |cx| {
            view! { embed_post(post: &post, entry: true) }.boxed()
        });
        assert!(html.contains("embed-post entry"), "{html}");
        assert!(html.contains("Bea Reposter"), "{html}");
        assert!(html.contains("reposted"), "{html}");
    }
}
