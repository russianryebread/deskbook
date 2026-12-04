use laravel::db::{self, values};
use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::{CollectionInvitation, User};

#[model]
pub struct CollectionContributor {
    pub id: u64,
    pub collection_id: u64,
    pub user_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl CollectionContributor {
    pub async fn grant(collection_id: u64, user_id: u64) -> laravel::Result<()> {
        let now = laravel::now().timestamp();
        db::table("collection_contributors")
            .insert_or_ignore([values! {
                collection_id: collection_id,
                user_id: user_id,
                created_at: now,
                updated_at: now,
            }])
            .await?;

        Ok(())
    }

    pub async fn revoke(collection_id: u64, user_id: u64) -> laravel::Result<()> {
        db::transaction(async |_| {
            if let Some(user) = User::find(user_id).await? {
                CollectionInvitation::query()
                    .filter(
                        CollectionInvitation::collection_id.eq(collection_id)
                            & CollectionInvitation::email.eq(user.email.to_lowercase()),
                    )
                    .delete()
                    .await?;
            }

            Self::query()
                .filter(Self::collection_id.eq(collection_id) & Self::user_id.eq(user_id))
                .delete()
                .await?;

            Ok(())
        })
        .await
    }
}
