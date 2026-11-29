//! The dialog that hands out the code of an embed.
//!
//! Rendered once per page for a signed-in visitor (`shell::globals`). Any button with
//! `data-act="embed"`, `data-embed-path` (the embed page, `/embed/@ada` or `/embed/@ada/<post>`)
//! and `data-embed-title` (the iframe's accessible name) opens it; `data-embed-profile` adds the
//! layout choice. `embed.js` fills the preview and the code from the choices and copies the code.

use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

use crate::{
    l10n::t,
    ui::{button::button, dialog::dialog},
};

/// The id of the dialog.
pub(crate) const EMBED_DIALOG: &str = "embed-code";

/// The layout and theme choices, the preview frame and the code, with a copy button.
#[component]
pub(crate) async fn embed_dialog(cx: &Cx) -> Result<impl View> {
    let title = t!(embed_dialog_title).resolve(cx).into_owned();
    let preview = t!(embed_preview).resolve(cx).into_owned();
    let layouts = [
        ("", t!(embed_layout_card).resolve(cx).into_owned()),
        ("posts", t!(embed_layout_posts).resolve(cx).into_owned()),
        ("full", t!(embed_layout_full).resolve(cx).into_owned()),
    ];
    let themes = [
        ("", t!(settings_theme_system).resolve(cx).into_owned()),
        ("light", t!(settings_theme_light).resolve(cx).into_owned()),
        ("dark", t!(settings_theme_dark).resolve(cx).into_owned()),
    ];
    Ok(view! {
        dialog(
            id: EMBED_DIALOG,
            title: &title,
            actions: Some(
                view! {
                    button(
                        attrs: attributes! { data-act="embed-copy" },
                        (t!(embed_copy))
                    )
                }.into(

                ),
            ),
            <div class="embed-dialog" data-c="embed-dialog">
                <p class="lead">(t!(embed_dialog_lead))</p>
                <fieldset class="choice" data-embed-layouts="" hidden="">
                    <legend>(t!(embed_layout))</legend>
                    for (value, label) in layouts {
                        <label>
                            <input
                                type="radio"
                                name="embed-layout"
                                value=(value)
                                checked=(value.is_empty().then_some(""))
                            >
                            <span>(label)</span>
                        </label>
                    }
                </fieldset>
                <fieldset class="choice">
                    <legend>(t!(settings_theme_mode))</legend>
                    for (value, label) in themes {
                        <label>
                            <input
                                type="radio"
                                name="embed-theme"
                                value=(value)
                                checked=(value.is_empty().then_some(""))
                            >
                            <span>(label)</span>
                        </label>
                    }
                </fieldset>
                <div class="preview">
                    <iframe data-embed-preview="" title=(&preview)></iframe>
                </div>
                <label class="code">
                    <span>(t!(embed_code))</span>
                    <textarea
                        readonly=""
                        rows="4"
                        spellcheck="false"
                        data-embed-code=""
                    ></textarea>
                </label>
            </div>
        )
    })
}

#[cfg(test)]
mod test {
    use topcoat::view::ViewExt;

    use super::*;
    use crate::testing::render;

    #[test]
    fn the_dialog_has_the_choices_the_preview_the_code_and_a_copy_button() {
        let html = render("en", |cx| view! { embed_dialog() }.boxed());
        assert!(html.contains(r#"<dialog id="embed-code""#), "{html}");
        assert_eq!(html.matches(r#"name="embed-layout""#).count(), 3, "{html}");
        assert_eq!(html.matches(r#"name="embed-theme""#).count(), 3, "{html}");
        assert!(html.contains("data-embed-layouts"), "{html}");
        assert!(html.contains("<iframe data-embed-preview"), "{html}");
        assert!(html.contains("data-embed-code"), "{html}");
        assert!(html.contains(r#"data-act="embed-copy""#), "{html}");
        assert!(html.contains("Copy code"), "{html}");
    }
}
