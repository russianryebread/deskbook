use laravel::auth::{Access, policy};
use laravel::db::Condition;
use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::{CollectionContributor, User, Workspace, WorkspacePolicy};

#[model]
pub struct Collection {
    pub id: u64,
    pub workspace_id: u64,
    pub slug: String,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Collection {
    pub const GENERAL_SLUG: &str = "general";

    pub fn accessible_for_drafting(user_id: u64) -> Condition {
        let owned_workspaces = Workspace::query()
            .filter(Workspace::owner_id.eq(user_id))
            .select_column(Workspace::id);
        let grants = CollectionContributor::query()
            .filter(CollectionContributor::user_id.eq(user_id))
            .select_column(CollectionContributor::collection_id);

        Self::workspace_id.is_in(owned_workspaces) | Self::id.is_in(grants)
    }
}

pub struct CollectionPolicy;

#[policy]
impl CollectionPolicy {
    pub async fn manage_access(user: &User, collection: &Collection) -> laravel::Result<Access> {
        let workspace = Workspace::find_or_fail(collection.workspace_id).await?;
        Ok(WorkspacePolicy::access(user, &workspace))
    }

    pub async fn contribute(user: &User, collection: &Collection) -> laravel::Result<Access> {
        let allowed = Collection::query()
            .filter(Collection::id.eq(collection.id) & Collection::accessible_for_drafting(user.id))
            .exists()
            .await?;

        Ok(if allowed {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        })
    }
}
