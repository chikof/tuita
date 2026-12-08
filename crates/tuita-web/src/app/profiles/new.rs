//! `/profiles/new`: the form that makes a profile for the account signed in at the account
//! service. Only central mode has it.

use topcoat::{
    Result,
    context::Cx,
    metadata::Metadata,
    router::{
        error::{not_found, see_other},
        page,
    },
    view::{View, view},
};

use crate::{
    auth::profile::{profile_form, title},
    session,
};

#[page(with(Metadata::from_fn(async |cx| title(cx).await)))]
async fn new_profile_page(cx: &Cx) -> Result<impl View> {
    if session::auth_url(cx).await?.is_none() {
        return Err(not_found().into());
    }
    if session::central_profiles(cx).await?.is_none() {
        let login = session::central_login_url(cx, Some("/profiles/new")).await?;
        return Err(see_other(login.unwrap_or_else(|| "/".to_owned())).into());
    }
    Ok(view! { profile_form() })
}
