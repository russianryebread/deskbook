use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct CollectionContributor {
    pub id: u64,
    pub collection_id: u64,
    pub user_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
