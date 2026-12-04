use app::models::{Article, Collection, User, Workspace};
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_owner_can_save_reopen_edit_and_search_a_draft(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspace")
        .acting_as(&owner)
        .form([("name", "Acme")])
        .await
        .assert_redirect_to("/");
    let workspace = Workspace::query()
        .filter(Workspace::owner_id.eq(owner.id))
        .first_or_fail()
        .await?;

    app.post("/articles")
        .acting_as(&owner)
        .from("/articles/create")
        .form([("title", " ")])
        .await
        .assert_redirect_back_with_errors(&["title"]);

    app.post("/articles")
        .acting_as(&owner)
        .form([("title", "Expense policy")])
        .await
        .assert_redirect();
    let draft = Article::query()
        .filter(Article::workspace_id.eq(workspace.id))
        .first_or_fail()
        .await?;
    let collection = Collection::find_or_fail(draft.collection_id).await?;
    assert_eq!(collection.workspace_id, workspace.id);
    assert_eq!(collection.name, "General");
    let url = format!("/articles/{}", draft.id);
    let edit_url = format!("{url}/edit");
    app.get(&url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Articles/Show")
        .equals("article.title", "Expense policy");
    app.get(&edit_url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Articles/Edit")
        .equals("article.title", "Expense policy");
    app.put(&url)
        .acting_as(&owner)
        .form([
            ("title", "Expense reimbursement"),
            ("body", "Submit receipts within 30 days."),
            ("edit_version", "1"),
        ])
        .await
        .assert_redirect_to(&url);
    app.put(&url)
        .acting_as(&owner)
        .from(&edit_url)
        .form([("title", "Old browser tab"), ("edit_version", "1")])
        .await
        .assert_redirect_back_with_errors(&["edit_version"]);
    app.assert_database_has(
        "articles",
        json!({
            "id": draft.id, "title": "Expense reimbursement", "body": "Submit receipts within 30 days.",
        }),
    )
    .await;

    app.get("/?search=RECEIPTS")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Articles/Index")
        .equals("articles.data.0.title", "Expense reimbursement")
        .missing("articles.data.0.body");

    Ok(())
}

#[laravel::test]
async fn drafts_are_private_to_their_workspace(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    app.post("/workspace")
        .acting_as(&owner)
        .form([("name", "Acme")])
        .await
        .assert_redirect_to("/");
    let workspace = Workspace::query()
        .filter(Workspace::owner_id.eq(owner.id))
        .first_or_fail()
        .await?;
    app.post("/workspace")
        .acting_as(&outsider)
        .form([("name", "Another company")])
        .await
        .assert_redirect_to("/");
    app.post("/articles")
        .acting_as(&owner)
        .form([("title", "Private policy")])
        .await
        .assert_redirect();
    let draft = Article::query()
        .filter(Article::workspace_id.eq(workspace.id))
        .first_or_fail()
        .await?;
    let url = format!("/articles/{}", draft.id);

    app.get(&url).await.assert_redirect_to("/login");
    app.get(&url).acting_as(&outsider).await.assert_not_found();
    app.get(format!("{url}/edit"))
        .acting_as(&outsider)
        .await
        .assert_not_found();
    app.put(&url)
        .acting_as(&outsider)
        .form([("title", " ")])
        .await
        .assert_not_found();
    app.get("/?search=policy")
        .acting_as(&outsider)
        .await
        .assert_inertia()
        .component("Articles/Index")
        .equals("articles.data", json!([]));
    app.assert_database_has("articles", json!({"id": draft.id, "title": "Private policy"}))
        .await;

    Ok(())
}
