//! The profile embeds: the card, the card with the newest posts, and the full profile.

use time::format_description::well_known::Rfc3339;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use tuita_server::dto::{PostDto, UserDto};

use crate::{
    embed::{ProfileKind, embed_frame::embed_frame, embed_post::embed_post},
    fmt::{acct_of, compact, handle_of, month_year},
    icons::Icon,
    l10n::{strip_isolates, t},
    paths,
    post::rich_text::{emote_text, rich_text, segments_of, short_url, user_name},
    ui::{
        avatar::{AvatarShape, avatar},
        dither_field::{FieldKind, dither_field},
        icon::icon,
    },
};

/// `user` as the embed `kind` draws it, in `user`'s ink.
///
/// - [`ProfileKind::Card`]: picture, name, handle and bio.
/// - [`ProfileKind::Posts`]: the card, then `posts` as list entries (or a line saying there are
///   none) and a link to the rest.
/// - [`ProfileKind::Full`]: the banner (the seeded dither field when there is none), the card, the
///   location, website and join date, and the post, following and follower counts.
///
/// `instance` is the instance's name, for the links out.
#[component]
pub(crate) async fn embed_profile(
    cx: &Cx,
    user: &UserDto,
    kind: ProfileKind,
    instance: &str,
    #[default] posts: &[PostDto],
) -> Result<impl View> {
    let acct = acct_of(&user.handle, user.domain.as_deref());
    let handle = handle_of(&user.handle, user.domain.as_deref());
    let profile = paths::profile(&acct);
    let full = kind == ProfileKind::Full;
    let listed = kind == ProfileKind::Posts;
    let shape = AvatarShape::from_name(user.avatar_shape.as_str()).unwrap_or_default();
    let segments = segments_of(&user.bio);
    let open = strip_isolates(&if listed {
        t!(embed_more_posts, instance: instance).resolve(cx)
    } else {
        t!(embed_open_profile, instance: instance).resolve(cx)
    });
    let created = user
        .created_at
        .format(&Rfc3339)
        .unwrap_or_else(|_| user.created_at.to_string());
    let joined = strip_isolates(&t!(profile_joined, date: month_year(cx, &created)).resolve(cx));
    let posts_count = strip_isolates(
        &t!(
            profile_posts,
            count: user.counts.posts,
            compact: compact(cx, i64::from(user.counts.posts)),
        )
        .resolve(cx),
    );
    let following = compact(cx, i64::from(user.counts.following));
    let followers = compact(cx, i64::from(user.counts.followers));
    let followers_label =
        strip_isolates(&t!(profile_followers, count: user.counts.followers).resolve(cx));
    let website = (!user.website.is_empty()).then(|| short_url(&user.website));
    let size = if full { 72 } else { 48 };

    Ok(view! {
        embed_frame(
            kind: kind.name(),
            ink: user.ink.as_str(),
            href: &profile,
            open: &open,
            instance: instance,
            <section
                class="embed-profile"
                data-c="embed-profile"
                data-user-id=(user.id.to_string())
            >
                if full {
                    <div class="banner">
                        if let Some(banner) = &user.banner_url {
                            <img src=(banner) alt="">
                        } else {
                            dither_field(
                                field: FieldKind::Seeded,
                                seed: user.handle.as_str(),
                                cell: 6,
                                opacity: 0.55
                            )
                        }
                    </div>
                }
                <header class="person">
                    <a class="face" href=(&profile) tabindex="-1" aria-hidden="true">
                        avatar(
                            seed: user.handle.as_str(),
                            src: user.avatar_url.as_deref(),
                            alt: "",
                            shape: shape,
                            ink: user.ink.as_str(),
                            size: size
                        )
                    </a>
                    <a class="who" href=(&profile)>
                        user_name(
                            name: &user.display_name,
                            verified: user.verified,
                            bot: user.bot,
                            emojis: &user.emojis
                        )
                        <span class="handle">(&handle)</span>
                    </a>
                </header>
                if !user.bio.is_empty() {
                    <p class="bio">
                        rich_text(
                            segments: &segments,
                            domain: user.domain.as_deref(),
                            emojis: &user.emojis
                        )
                    </p>
                }
                if full {
                    <p class="facts">
                        if !user.location.is_empty() {
                            <span class="item">
                                icon(name: Icon::MapPin, size: 14)
                                <span translate="no">
                                    emote_text(text: &user.location, emojis: &user.emojis)
                                </span>
                            </span>
                        }
                        if let Some(short) = &website {
                            <span class="item">
                                icon(name: Icon::Link, size: 14)
                                <a href=(&user.website) rel="noopener noreferrer nofollow">
                                    (short)
                                </a>
                            </span>
                        }
                        <span class="item">
                            icon(name: Icon::Calendar, size: 14)
                            (&joined)
                        </span>
                    </p>
                    <p class="counts" aria-label=(t!(profile_counts))>
                        <span>(&posts_count)</span>
                        <a href=(paths::following(&acct))>
                            <b>(&following)</b>
                            " "
                            (t!(profile_following_label))
                        </a>
                        <a href=(paths::followers(&acct))>
                            <b>(&followers)</b>
                            " "
                            (&followers_label)
                        </a>
                    </p>
                }
                if listed {
                    if posts.is_empty() {
                        <p class="empty">(t!(embed_no_posts))</p>
                    } else {
                        <div class="posts" role="list">
                            for post in posts {
                                <div role="listitem">
                                    embed_post(post: post, entry: true)
                                </div>
                            }
                        </div>
                    }
                }
            </section>
        )
    })
}

#[cfg(test)]
mod test {
    use topcoat::view::ViewExt;

    use super::*;
    use crate::{post::testing::sample_post, profile::testing, testing::render};

    fn ada() -> UserDto {
        let mut user = testing::user("ada");
        user.display_name = "Ada Lovelace".to_owned();
        user.bio = "Notes on the engine".to_owned();
        user.location = "London".to_owned();
        user.counts.followers = 1200;
        user.counts.following = 3;
        user.counts.posts = 42;
        user
    }

    fn draw(kind: ProfileKind, posts: Vec<PostDto>) -> String {
        let user = ada();
        render("en", move |cx| {
            view! {
                embed_profile(
                    user: &user,
                    kind: kind,
                    instance: "Social",
                    posts: &posts
                )
            }
            .boxed()
        })
    }

    #[test]
    fn the_card_is_the_person_and_the_bio_only() {
        let html = draw(ProfileKind::Card, Vec::new());
        assert!(html.contains(r#"data-kind="card""#), "{html}");
        assert!(html.contains("Ada Lovelace"), "{html}");
        assert!(html.contains("Notes on the engine"), "{html}");
        assert!(!html.contains(r#"class="banner""#), "{html}");
        assert!(!html.contains("London"), "{html}");
        assert!(!html.contains(r#"data-c="embed-post""#), "{html}");
        assert!(html.contains("View profile on Social"), "{html}");
    }

    #[test]
    fn the_full_profile_has_the_banner_facts_and_counts() {
        let html = draw(ProfileKind::Full, Vec::new());
        assert!(html.contains(r#"class="banner""#), "{html}");
        assert!(html.contains("London"), "{html}");
        assert!(html.contains("Joined"), "{html}");
        assert!(html.contains("42 posts"), "{html}");
        assert!(html.contains("<b>1.2K</b>"), "{html}");
        assert!(html.contains("Followers"), "{html}");
        assert!(html.contains("Following"), "{html}");
    }

    #[test]
    fn the_list_shows_the_posts_or_says_there_are_none() {
        let html = draw(ProfileKind::Posts, vec![sample_post(), sample_post()]);
        assert_eq!(html.matches(r#"data-c="embed-post""#).count(), 2, "{html}");
        assert!(html.contains("More posts on Social"), "{html}");

        let empty = draw(ProfileKind::Posts, Vec::new());
        assert!(empty.contains(r#"class="empty""#), "{empty}");
    }
}
