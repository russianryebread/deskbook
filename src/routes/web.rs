use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{
    articles, collection_articles, collection_contributors, collection_invitation_acceptances, collection_invitations,
    registrations, sessions, workspaces,
};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route
            .post("/login", sessions::store)
            .middleware(Throttle::per_minute(10).bucket("login"));
        route.get("/register", registrations::create);
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_minute(5).bucket("registration"));
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", articles::index);
        route.post("/logout", sessions::destroy);
        route.get("/workspace/create", workspaces::create);
        route.post("/workspace", workspaces::store);
        route.get("/articles/create", articles::create);
        route.post("/articles", articles::store);
        route.get("/articles/{article}", articles::show);
        route.get("/articles/{article}/edit", articles::edit);
        route.put("/articles/{article}", articles::update);
        route.get("/collections/{collection}/articles", collection_articles::index);
        route.post("/collections/{collection}/articles", collection_articles::store);
        route.put(
            "/collections/{collection}/contributors/{user}",
            collection_contributors::store,
        );
        route.delete(
            "/collections/{collection}/contributors/{user}",
            collection_contributors::destroy,
        );
        route.post("/collections/{collection}/invitations", collection_invitations::store);
        route.delete("/collections/{collection}/invitations", collection_invitations::destroy);
        route.post(
            "/collections/{collection}/invitation-acceptance",
            collection_invitation_acceptances::store,
        );
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
