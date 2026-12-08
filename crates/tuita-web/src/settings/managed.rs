//! What central auth mode shows where local mode has a password, devices or passkeys section: the
//! account service owns them, so the page links there.

use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

use crate::{
    l10n::t,
    settings::{card::setting_card, page::settings_page},
};

/// A card that says the account service owns this and links to its account panel.
#[component]
pub(crate) async fn managed_card(cx: &Cx, auth_url: &str) -> Result<impl View> {
    let href = format!("{auth_url}/account");
    Ok(view! {
        setting_card(
            title: t!(settings_central_link).resolve(cx).into_owned(),
            description: t!(settings_central_desc).resolve(cx).into_owned(),
            <a class="edit" data-c="account-edit" href=(&href)>
                (t!(settings_central_link))
            </a>
        )
    })
}

/// A whole section page of [`managed_card`].
#[component]
pub(crate) async fn managed(cx: &Cx, #[into] title: String, auth_url: &str) -> Result<impl View> {
    Ok(view! {
        settings_page(title: &title, managed_card(auth_url: auth_url))
    })
}
