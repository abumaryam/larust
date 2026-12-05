use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_from_admin_pages_to_login(app: Application) {
    for path in [
        "/admin",
        "/admin/dashboard",
        "/admin/categories",
        "/admin/posts",
        "/admin/profile",
    ] {
        app.get(path).await.assert_redirect_to("/login");
    }
}

#[laravel::test]
async fn authenticated_users_can_access_admin_pages(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Dashboard")
        .equals("auth.user.name", user.name.as_str());

    app.get("/admin/categories")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Categories/Index");

    app.get("/admin/posts")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Posts/Index");

    app.get("/admin/profile")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Profile");

    Ok(())
}
