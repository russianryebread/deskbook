use laravel::db;
use laravel::model::{model, row};
use laravel::time::{Dates, Timestamp, ToSpan};
use sha2::{Digest, Sha256};

use crate::models::{CollectionContributor, User};

#[model]
pub struct CollectionInvitation {
    pub id: u64,
    pub collection_id: u64,
    pub email: String,
    #[serde(skip)]
    pub token_digest: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl CollectionInvitation {
    pub async fn issue(collection_id: u64, email: String) -> laravel::Result<(String, Timestamp)> {
        let token = laravel::str::random(40);
        let expires_at = laravel::now().plus(168.hours()).timestamp();
        Self::upsert(
            row!([Self {
                collection_id: collection_id,
                email: email,
                token_digest: Self::digest(&token),
                expires_at: expires_at,
            }]),
            (Self::collection_id, Self::email),
            (Self::token_digest, Self::expires_at),
        )
        .await?;

        Ok((token, expires_at))
    }

    pub async fn redeem(collection_id: u64, user: &User, token: &str) -> laravel::Result<()> {
        db::transaction(async |_| {
            let consumed = Self::query()
                .filter(
                    Self::collection_id.eq(collection_id)
                        & Self::email.eq(user.email.to_lowercase())
                        & Self::token_digest.eq(Self::digest(token))
                        & Self::expires_at.gt(laravel::now().timestamp()),
                )
                .delete()
                .await?;
            if consumed == 0 {
                return Err(laravel::abort(404));
            }

            CollectionContributor::grant(collection_id, user.id).await
        })
        .await
    }

    fn digest(token: &str) -> String {
        hex::encode(Sha256::digest(token))
    }
}
