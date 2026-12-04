use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Collection, User, Workspace};

use super::articles;

#[laravel::input]
#[validate(authenticated)]
pub struct NewWorkspace {
    #[validate(required, max_length(120))]
    name: String,
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    if Workspace::first_where(Workspace::owner_id.eq(user.id)).await?.is_some() {
        return Ok(redirect!(articles::index).into_response());
    }

    Ok(inertia::render("Workspaces/Create", props! {}).into_response())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewWorkspace>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let workspace = Workspace::first_or_create(
            Workspace::owner_id.eq(user.id),
            create!(Workspace {
                owner_id: user.id,
                name: form.name
            }),
        )
        .await?;

        Collection::first_or_create(
            Collection::workspace_id.eq(workspace.id) & Collection::slug.eq(Collection::GENERAL_SLUG),
            create!(Collection {
                workspace_id: workspace.id,
                slug: Collection::GENERAL_SLUG,
                name: "General",
            }),
        )
        .await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(articles::index))
}
