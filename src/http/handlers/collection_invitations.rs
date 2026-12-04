use laravel::http::{Created, NoContent};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Collection, CollectionInvitation, CollectionPolicy};

#[laravel::input]
#[validate(authorize(CollectionPolicy::manage_access, route("collection")))]
pub struct InvitationRecipient {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
}

pub async fn store(collection: Collection, Valid(recipient): Valid<InvitationRecipient>) -> laravel::Result<Response> {
    let (token, expires_at) = CollectionInvitation::issue(collection.id, recipient.email).await?;

    Ok(Created(json!({ "token": token, "expires_at": expires_at })).with_header("cache-control", "no-store"))
}

pub async fn destroy(
    collection: Collection,
    Valid(recipient): Valid<InvitationRecipient>,
) -> laravel::Result<NoContent> {
    CollectionInvitation::query()
        .filter(CollectionInvitation::collection_id.eq(collection.id) & CollectionInvitation::email.eq(recipient.email))
        .delete()
        .await?;

    Ok(NoContent)
}
