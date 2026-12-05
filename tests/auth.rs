use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_can_view_the_login_page(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login");
}

#[laravel::test]
async fn authenticated_users_are_redirected_from_login_to_admin(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin");

    Ok(())
}

#[laravel::test]
async fn users_can_log_in_and_access_admin(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret-password" }).await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "secret-password")])
        .await;

    response
        .assert_redirect_to("/admin")
        .assert_authenticated_as(&user);

    app.get("/admin")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Dashboard")
        .equals("auth.user.email", user.email.as_str());

    Ok(())
}

#[laravel::test]
async fn login_fails_with_invalid_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret-password" }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_guest()
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn default_admin_from_migration_can_log_in(app: Application) {
    let response = app
        .post("/login")
        .form([("email", "admin@email.com"), ("password", "password123")])
        .await;

    response.assert_redirect_to("/admin").assert_authenticated();

    app.get("/admin")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Dashboard")
        .equals("auth.user.email", "admin@email.com");
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app.post("/logout").acting_as(&user).await;

    response.assert_redirect_to("/").assert_guest();

    app.get("/admin")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/login");

    Ok(())
}
