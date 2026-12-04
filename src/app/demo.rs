//! `POST /demo`: one click from the landing page signs a visitor in as the read-only Demo User.

use topcoat::{
    Result,
    context::Cx,
    router::{
        error::{SeeOther, see_other},
        route,
    },
};

use crate::{app::auth, features::users};

// shortcut: every click adds a sessions row, and expired rows are never deleted; add a cleanup
// job if the table grows.
#[route(POST "/demo")]
async fn try_demo(cx: &Cx) -> Result<SeeOther> {
    let id = users::demo_user().await?;
    auth::begin_session(cx, id).await?;
    Ok(see_other("/"))
}
