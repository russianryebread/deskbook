use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{Article, User, Workspace, WorkspacePolicy};

use super::workspaces;

#[laravel::input(fills = Article)]
#[validate(authenticated)]
pub struct Draft {
    #[validate(required, max_length(180))]
    title: String,
    #[validate(max_length(50000))]
    body: Option<String>,
    #[fill(skip)]
    edit_version: Option<i64>,
}

#[laravel::query]
pub struct ArticleFilters {
    #[validate(max_length(180))]
    search: Option<String>,
}

#[derive(Serialize)]
struct ArticleSummary {
    id: u64,
    title: String,
}

#[laravel::auth::page(home)]
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ArticleFilters>,
) -> laravel::Result<Response> {
    let Some(workspace) = Workspace::first_where(Workspace::owner_id.eq(user.id)).await? else {
        return Ok(redirect!(workspaces::create).into_response());
    };

    let search = filters.search.unwrap_or_default();
    let search = search.trim();
    let mut articles = Article::query().filter(Article::workspace_id.eq(workspace.id));
    if !search.is_empty() {
        articles = articles.filter(Article::title.contains(search) | Article::body.contains(search));
    }

    let articles = articles
        .order_by(Article::updated_at.desc())
        .order_by(Article::id.desc())
        .simple_paginate(20)
        .await?
        .with_query_string()
        .map(|article| ArticleSummary {
            id: article.id,
            title: article.title,
        });

    Ok(inertia::render(
        "Articles/Index",
        props! {
            workspace => workspace.name,
            articles => articles,
            search => search,
        },
    )
    .into_response())
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let Some(workspace) = Workspace::first_where(Workspace::owner_id.eq(user.id)).await? else {
        return Ok(redirect!(workspaces::create).into_response());
    };

    Ok(inertia::render(
        "Articles/Edit",
        props! {
            workspace => workspace.name,
        },
    )
    .into_response())
}

pub async fn store(Authenticated(user): Authenticated<User>, Valid(form): Valid<Draft>) -> laravel::Result<Redirect> {
    let Some(workspace) = Workspace::first_where(Workspace::owner_id.eq(user.id)).await? else {
        return Ok(redirect!(workspaces::create));
    };

    let collection = workspace.general_collection().await?;
    let article = create!(Article {
        workspace_id: workspace.id,
        collection_id: collection.id,
        ..form
    })
    .await?;

    Ok(redirect!(show, &article))
}

pub async fn show(user: Authenticated<User>, article: Article) -> laravel::Result<Page> {
    let workspace = article_workspace(&user, &article).await?;

    Ok(inertia::render(
        "Articles/Show",
        props! {
            workspace => workspace.name,
            article => article,
        },
    ))
}

pub async fn edit(user: Authenticated<User>, article: Article) -> laravel::Result<Page> {
    let workspace = article_workspace(&user, &article).await?;

    Ok(inertia::render(
        "Articles/Edit",
        props! {
            workspace => workspace.name,
            article => article,
        },
    ))
}

pub async fn update(user: Authenticated<User>, article: Article, request: Request) -> laravel::Result<Redirect> {
    article_workspace(&user, &article).await?;
    let form: Draft = request.validate().await?;
    let Some(edit_version) = form.edit_version else {
        invalid!(edit_version => "Reopen the draft before saving.");
    };
    let draft = Article::query().filter(Article::id.eq(article.id) & Article::edit_version.eq(edit_version));
    let updated = update!(draft { edit_version += 1, ..form }).await?;
    if updated == 0 {
        invalid!(edit_version => "This draft changed while you were editing. Copy your changes, then reopen the draft.");
    }

    Ok(redirect!(show, &article))
}

async fn article_workspace(user: &User, article: &Article) -> laravel::Result<Workspace> {
    let workspace = Workspace::find_or_fail(article.workspace_id).await?;
    user.authorize(WorkspacePolicy::access, &workspace).await?;

    Ok(workspace)
}
