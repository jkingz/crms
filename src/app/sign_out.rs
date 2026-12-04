//! `POST /sign-out`: ends the session in the browser and in the database (#44).

use topcoat::{
    Result,
    context::Cx,
    router::{
        error::{SeeOther, see_other},
        route,
    },
    session,
};

use crate::{app::gate, features::users};

#[route(POST)]
async fn sign_out(cx: &Cx) -> Result<SeeOther> {
    if let Some(hash) = session::stop(cx).await? {
        users::end_session(&hash[..]).await?;
    }
    Ok(see_other(gate::WELCOME))
}
