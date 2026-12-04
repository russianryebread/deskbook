use laravel::auth::Auth;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::User;

use super::workspaces;

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(120))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("Auth/Register", props! {})
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<Registration>) -> laravel::Result<Redirect> {
    let result = create!(User {
        name: form.name,
        email: form.email,
        password: &form.password,
    })
    .await;
    let user = match result {
        Ok(user) => user,
        Err(error) if db::is_unique_violation(&error) => {
            invalid!(email => "The email has already been taken.");
        }
        Err(error) => return Err(error),
    };

    auth.login(&user).await?;

    Ok(redirect!(workspaces::create))
}
