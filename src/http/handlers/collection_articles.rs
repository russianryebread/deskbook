use laravel::auth::Authenticated;
use laravel::pagination::SimplePaginator;
use laravel::prelude::*;

use crate::models::{Article, Collection, CollectionPolicy, User};

use super::articles::{self, ArticleFilters, ArticleSummary, Draft};

pub async fn index(
    user: Authenticated<User>,
    collection: Collection,
    Query(filters): Query<ArticleFilters>,
) -> laravel::Result<Json<SimplePaginator<ArticleSummary>>> {
    user.authorize(CollectionPolicy::contribute, &collection).await?;

    let accessible_collections = Collection::query()
        .filter(Collection::accessible_for_drafting(user.id))
        .select_column(Collection::id);
    let articles = articles::draft_summaries(
        Article::collection_id.eq(collection.id) & Article::collection_id.is_in(accessible_collections),
        filters.search(),
    )
    .await?;

    Ok(Json(articles))
}

pub async fn store(user: Authenticated<User>, collection: Collection, request: Request) -> laravel::Result<Redirect> {
    user.authorize(CollectionPolicy::contribute, &collection).await?;
    let form: Draft = request.validate().await?;
    let article = articles::save_new_draft(&collection, form).await?;

    Ok(redirect!(articles::show, &article))
}
