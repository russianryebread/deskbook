use laravel::auth::Authenticated;
use laravel::http::NoContent;
use laravel::prelude::*;

use crate::models::{Collection, CollectionInvitation, User};

#[laravel::input]
#[validate(authenticated)]
pub struct InvitationToken {
    #[validate(required, min_length(40), max_length(40))]
    token: String,
}

pub async fn store(
    user: Authenticated<User>,
    collection: Collection,
    Valid(invitation): Valid<InvitationToken>,
) -> laravel::Result<NoContent> {
    CollectionInvitation::redeem(collection.id, &user, &invitation.token).await?;

    Ok(NoContent)
}
