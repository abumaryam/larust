use app::models::{Category, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_manage_categories(app: Application) -> laravel::Result<()> {
    let category = create!(Category {
        category_name: "Teknologi",
    })
    .await?;

    app.get("/admin/categories")
        .await
        .assert_redirect_to("/login");

    app.post("/admin/categories")
        .form([("category_name", "Berita")])
        .await
        .assert_redirect_to("/login");

    app.put(format!("/admin/categories/{}", category.id))
        .form([("category_name", "Diubah")])
        .await
        .assert_redirect_to("/login");

    app.delete(format!("/admin/categories/{}", category.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_list_create_update_and_delete_categories(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/categories")
        .acting_as(&user)
        .form([("category_name", "Pemrograman")])
        .await
        .assert_redirect_to("/admin/categories");

    let created = Category::first_where(Category::category_name.eq("Pemrograman"))
        .await?
        .expect("category should be created");

    app.get("/admin/categories")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Categories/Index")
        .has_count("categories", 1)
        .equals("categories.0.category_name", "Pemrograman");

    app.put(format!("/admin/categories/{}", created.id))
        .acting_as(&user)
        .form([("category_name", "Rust & Svelte")])
        .await
        .assert_redirect_to("/admin/categories");

    let updated = Category::find(created.id).await?.expect("category exists");
    assert_eq!(updated.category_name, "Rust & Svelte");

    app.delete(format!("/admin/categories/{}", created.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/categories");

    assert!(Category::find(created.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn category_name_is_required(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/categories")
        .acting_as(&user)
        .form([("category_name", "")])
        .await
        .assert_invalid(&["category_name"]);

    Ok(())
}
