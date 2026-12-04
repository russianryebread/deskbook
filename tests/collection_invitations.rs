use app::models::{Collection, User, Workspace};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn an_invitee_can_redeem_a_token_for_only_the_invited_collection(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let collection = create_workspace(&app, &owner).await?;
    let other_collection = create!(Collection {
        workspace_id: collection.workspace_id,
        slug: "private",
        name: "Private",
    })
    .await?;
    let invitations = format!("/collections/{}/invitations", collection.id);
    let acceptance = format!("/collections/{}/invitation-acceptance", collection.id);
    let articles = format!("/collections/{}/articles", collection.id);
    let email = "teammate@example.com";

    app.post(&invitations).await.assert_redirect_to("/login");
    app.post(&invitations)
        .acting_as(&outsider)
        .json(json!({ "email": "invalid" }))
        .await
        .assert_not_found();
    app.post(&invitations)
        .acting_as(&owner)
        .json(json!({ "email": "invalid" }))
        .await
        .assert_status(422);
    let response = app
        .post(&invitations)
        .acting_as(&owner)
        .json(json!({ "email": email.to_uppercase() }))
        .await;
    response.assert_created().assert_header("cache-control", "no-store");
    let body = response.json();
    let token = body["token"].as_str().expect("issued token");
    app.assert_database_has(
        "collection_invitations",
        json!({ "collection_id": collection.id, "email": email }),
    )
    .await;
    app.assert_database_missing("collection_invitations", json!({ "token_digest": token }))
        .await;

    app.post(&acceptance).await.assert_redirect_to("/login");
    app.post(&acceptance)
        .acting_as(&outsider)
        .json(json!({ "token": token }))
        .await
        .assert_not_found();

    let registration = app
        .post("/register")
        .form([
            ("name", "Teammate"),
            ("email", email),
            ("password", "Sample passphrase 42!"),
            ("password_confirmation", "Sample passphrase 42!"),
        ])
        .await;
    registration.assert_redirect_to("/workspace/create");
    let invitee = User::query().filter(User::email.eq(email)).first_or_fail().await?;
    app.get(&articles).acting_as(&invitee).await.assert_not_found();
    app.post(format!("/collections/{}/invitation-acceptance", other_collection.id))
        .acting_as(&invitee)
        .json(json!({ "token": token }))
        .await
        .assert_not_found();
    app.post(&acceptance)
        .with_cookies_from(&registration)
        .json(json!({ "token": token }))
        .await
        .assert_status(204);
    app.get(&articles).acting_as(&invitee).await.assert_ok();
    app.get(format!("/collections/{}/articles", other_collection.id))
        .acting_as(&invitee)
        .await
        .assert_not_found();
    app.assert_database_count("collection_contributors", 1).await;

    let grant = format!("/collections/{}/contributors/{}", collection.id, invitee.id);
    app.delete(&grant).acting_as(&owner).await.assert_status(204);
    app.post(&acceptance)
        .acting_as(&invitee)
        .json(json!({ "token": token }))
        .await
        .assert_not_found();
    app.get(&articles).acting_as(&invitee).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn replaced_canceled_and_expired_invitations_cannot_be_redeemed(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let invitee = User::factory().create().await?;
    let collection = create_workspace(&app, &owner).await?;
    let invitations = format!("/collections/{}/invitations", collection.id);
    let acceptance = format!("/collections/{}/invitation-acceptance", collection.id);

    let original = issue(&app, &invitations, &owner, &invitee.email).await;
    let replacement = issue(&app, &invitations, &owner, &invitee.email).await;
    app.assert_database_count("collection_invitations", 1).await;
    app.post(&acceptance)
        .acting_as(&invitee)
        .json(json!({ "token": original }))
        .await
        .assert_not_found();

    app.delete(&invitations)
        .acting_as(&invitee)
        .json(json!({ "email": invitee.email }))
        .await
        .assert_not_found();
    app.assert_database_count("collection_invitations", 1).await;
    app.delete(&invitations)
        .acting_as(&owner)
        .json(json!({ "email": invitee.email }))
        .await
        .assert_status(204);
    app.post(&acceptance)
        .acting_as(&invitee)
        .json(json!({ "token": replacement }))
        .await
        .assert_not_found();

    let expiring = issue(&app, &invitations, &owner, &invitee.email).await;
    app.travel(168.hours());
    app.post(&acceptance)
        .acting_as(&invitee)
        .json(json!({ "token": expiring }))
        .await
        .assert_not_found();
    app.assert_database_count("collection_contributors", 0).await;

    Ok(())
}

#[laravel::test]
async fn removing_a_contributor_cancels_a_pending_invitation_for_the_same_collection(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let contributor = User::factory().create().await?;
    let collection = create_workspace(&app, &owner).await?;
    let invitations = format!("/collections/{}/invitations", collection.id);
    let acceptance = format!("/collections/{}/invitation-acceptance", collection.id);
    let grant = format!("/collections/{}/contributors/{}", collection.id, contributor.id);

    app.put(&grant).acting_as(&owner).await.assert_status(204);
    let token = issue(&app, &invitations, &owner, &contributor.email).await;
    app.delete(&grant).acting_as(&owner).await.assert_status(204);
    app.post(&acceptance)
        .acting_as(&contributor)
        .json(json!({ "token": token }))
        .await
        .assert_not_found();
    app.assert_database_count("collection_contributors", 0).await;

    Ok(())
}

async fn create_workspace(app: &Application, owner: &User) -> laravel::Result<Collection> {
    app.post("/workspace")
        .acting_as(owner)
        .form([("name", "Acme")])
        .await
        .assert_redirect_to("/");
    Workspace::query()
        .filter(Workspace::owner_id.eq(owner.id))
        .first_or_fail()
        .await?
        .general_collection()
        .await
}

async fn issue(app: &Application, invitations: &str, owner: &User, email: &str) -> String {
    let response = app
        .post(invitations)
        .acting_as(owner)
        .json(json!({ "email": email }))
        .await;
    response.assert_created();
    response.json()["token"].as_str().expect("issued token").to_owned()
}
