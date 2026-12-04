use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Article {
    pub id: u64,
    pub workspace_id: u64,
    pub collection_id: u64,
    pub title: String,
    pub body: Option<String>,
    #[default]
    pub edit_version: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
