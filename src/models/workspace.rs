use laravel::auth::{Access, policy};
use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::{Collection, User};

#[model]
pub struct Workspace {
    pub id: u64,
    pub owner_id: u64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Workspace {
    pub async fn general_collection(&self) -> laravel::Result<Collection> {
        Collection::query()
            .filter(Collection::workspace_id.eq(self.id) & Collection::slug.eq(Collection::GENERAL_SLUG))
            .first_or_fail()
            .await
    }
}

pub struct WorkspacePolicy;

#[policy]
impl WorkspacePolicy {
    pub fn access(user: &User, workspace: &Workspace) -> Access {
        if user.id == workspace.owner_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
