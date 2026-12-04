use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_owner_can_register_create_a_workspace_sign_out_and_sign_back_in(app: Application) -> laravel::Result<()> {
    app.get("/").await.assert_redirect_to("/login");
    app.get("/login").await.assert_inertia().component("Auth/Login");

    let registration = app
        .post("/register")
        .form([
            ("name", "Taylor"),
            ("email", "Taylor@example.com"),
            ("password", "Sample passphrase 42!"),
            ("password_confirmation", "Sample passphrase 42!"),
        ])
        .await;
    registration.assert_redirect_to("/workspace/create");
    app.assert_database_has("users", json!({"email": "taylor@example.com"}))
        .await;

    let created = app
        .post("/workspace")
        .with_cookies_from(&registration)
        .form([("name", "Acme Support")])
        .await;
    created.assert_redirect_to("/");
    let home = app.get("/").with_cookies_from(&created).await;
    home.assert_inertia()
        .component("Articles/Index")
        .equals("workspace", "Acme Support");

    let logged_out = app.post("/logout").with_cookies_from(&home).await;
    logged_out.assert_redirect_to("/login");
    app.get("/")
        .with_cookies_from(&logged_out)
        .await
        .assert_redirect_to("/login");

    let attempt = app
        .post("/login")
        .form([("email", "TAYLOR@example.com"), ("password", "Sample passphrase 42!")])
        .await;
    attempt.assert_redirect_to("/");
    app.get("/")
        .with_cookies_from(&attempt)
        .await
        .assert_inertia()
        .component("Articles/Index")
        .equals("workspace", "Acme Support");

    Ok(())
}

#[laravel::test]
async fn invalid_credentials_return_a_form_error(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "incorrect")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}
