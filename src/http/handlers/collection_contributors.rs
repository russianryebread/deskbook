use laravel::auth::Authenticated;
use laravel::http::NoContent;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Collection, CollectionContributor, User, Workspace, WorkspacePolicy};

pub async fn store(owner: Authenticated<User>, collection: Collection, request: Request) -> laravel::Result<NoContent> {
    authorize_owner(&owner, &collection).await?;
    let user = User::find_or_fail(request.route_as::<u64>("user")?).await?;
    CollectionContributor::first_or_create(
        CollectionContributor::collection_id.eq(collection.id) & CollectionContributor::user_id.eq(user.id),
        create!(CollectionContributor {
            collection_id: collection.id,
            user_id: user.id
        }),
    )
    .await?;

    Ok(NoContent)
}

pub async fn destroy(
    owner: Authenticated<User>,
    collection: Collection,
    request: Request,
) -> laravel::Result<NoContent> {
    authorize_owner(&owner, &collection).await?;
    let user_id: u64 = request.route_as("user")?;
    CollectionContributor::query()
        .filter(CollectionContributor::collection_id.eq(collection.id) & CollectionContributor::user_id.eq(user_id))
        .delete()
        .await?;

    Ok(NoContent)
}

async fn authorize_owner(owner: &User, collection: &Collection) -> laravel::Result<()> {
    let workspace = Workspace::find_or_fail(collection.workspace_id).await?;
    owner.authorize(WorkspacePolicy::access, &workspace).await?;

    Ok(())
}
