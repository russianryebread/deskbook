use app::models::{Article, Collection, User, Workspace};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_owner_can_grant_and_revoke_draft_access_to_one_collection(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let contributor = User::factory().create().await?;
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
    let general = workspace.general_collection().await?;
    let restricted = create!(Collection {
        workspace_id: workspace.id,
        slug: "restricted",
        name: "Restricted"
    })
    .await?;
    let shared_article = create!(Article {
        workspace_id: workspace.id,
        collection_id: general.id,
        title: "Expense policy",
    })
    .await?;
    let private_article = create!(Article {
        workspace_id: workspace.id,
        collection_id: restricted.id,
        title: "Expense exceptions",
    })
    .await?;

    let grant = format!("/collections/{}/contributors/{}", general.id, contributor.id);
    let collection = format!("/collections/{}/articles", general.id);
    let restricted_collection = format!("/collections/{}/articles", restricted.id);
    let article = format!("/articles/{}", shared_article.id);
    let edit = format!("{article}/edit");

    app.put(&grant).await.assert_redirect_to("/login");
    app.put(&grant).acting_as(&outsider).await.assert_not_found();
    app.get(&collection).acting_as(&contributor).await.assert_not_found();
    app.get(&article).acting_as(&contributor).await.assert_not_found();
    app.put(&grant).acting_as(&owner).await.assert_status(204);
    app.put(&grant).acting_as(&owner).await.assert_status(204);
    app.assert_database_count("collection_contributors", 1).await;
    app.delete(&grant).acting_as(&contributor).await.assert_not_found();

    app.get(format!("{collection}?search=expense"))
        .acting_as(&contributor)
        .await
        .assert_ok()
        .assert_json_path("data", json!([{"id": shared_article.id, "title": "Expense policy"}]));
    app.get(&edit)
        .acting_as(&contributor)
        .await
        .assert_inertia()
        .component("Articles/Edit")
        .equals("article.title", "Expense policy");
    app.put(&article)
        .acting_as(&contributor)
        .form([("title", "Expense guide"), ("edit_version", "1")])
        .await
        .assert_redirect_to(&article);
    app.post(&collection)
        .acting_as(&contributor)
        .form([("title", " ")])
        .from(&article)
        .await
        .assert_redirect_back_with_errors(&["title"]);
    app.post(&collection)
        .acting_as(&contributor)
        .form([("title", "Expense FAQ")])
        .await
        .assert_redirect();
    app.assert_database_has("articles", json!({"collection_id": general.id, "title": "Expense FAQ"}))
        .await;

    app.get(format!("/articles/{}", private_article.id))
        .acting_as(&contributor)
        .await
        .assert_not_found();
    app.get(&restricted_collection)
        .acting_as(&contributor)
        .await
        .assert_not_found();
    app.post(&restricted_collection)
        .acting_as(&contributor)
        .form([("title", "Private draft")])
        .await
        .assert_not_found();

    app.delete(&grant).acting_as(&owner).await.assert_status(204);
    app.delete(&grant).acting_as(&owner).await.assert_status(204);
    app.get(&collection).acting_as(&contributor).await.assert_not_found();
    app.get(&article).acting_as(&contributor).await.assert_not_found();
    app.put(&article)
        .acting_as(&contributor)
        .form([("title", "Revoked edit"), ("edit_version", "2")])
        .await
        .assert_not_found();
    app.get(&article)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Articles/Show")
        .equals("article.title", "Expense guide");

    Ok(())
}
