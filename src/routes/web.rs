use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{categories, dashboard, hello, posts, sessions, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/hello", hello::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route.prefix("/admin").group(|route| {
            route.get("/", dashboard::show);
            route.inertia("/dashboard", "Admin/Dashboard");

            route.get("/categories", categories::index);
            route.post("/categories", categories::store);
            route.put("/categories/{category}", categories::update);
            route.delete("/categories/{category}", categories::destroy);

            route.get("/posts", posts::index);
            route.get("/posts/create", posts::create);
            route.post("/posts", posts::store);
            route.get("/posts/{post}/edit", posts::edit);
            route.put("/posts/{post}", posts::update);
            route.delete("/posts/{post}", posts::destroy);
            route.inertia("/profile", "Admin/Profile");
        });
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
