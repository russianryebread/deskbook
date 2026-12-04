use laravel::model::model;
use laravel::time::Timestamp;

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
}
