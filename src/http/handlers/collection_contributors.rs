use laravel::auth::Authenticated;
use laravel::http::NoContent;
use laravel::prelude::*;

use crate::models::{Collection, CollectionContributor, CollectionPolicy, User};

pub async fn store(owner: Authenticated<User>, collection: Collection, request: Request) -> laravel::Result<NoContent> {
    owner.authorize(CollectionPolicy::manage_access, &collection).await?;
    let user = User::find_or_fail(request.route_as::<u64>("user")?).await?;
    CollectionContributor::grant(collection.id, user.id).await?;

    Ok(NoContent)
}

pub async fn destroy(
    owner: Authenticated<User>,
    collection: Collection,
    request: Request,
) -> laravel::Result<NoContent> {
    owner.authorize(CollectionPolicy::manage_access, &collection).await?;
    let user_id: u64 = request.route_as("user")?;
    CollectionContributor::revoke(collection.id, user_id).await?;

    Ok(NoContent)
}
