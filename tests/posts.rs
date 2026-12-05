use app::models::{Category, Post, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_manage_posts(app: Application) -> laravel::Result<()> {
    let category = create!(Category {
        category_name: "Teknologi",
    })
    .await?;
    let post = create!(Post {
        category_id: category.id,
        title: "Judul Awal",
        content: "<p>Isi awal</p>",
    })
    .await?;

    app.get("/admin/posts").await.assert_redirect_to("/login");
    app.get("/admin/posts/create")
        .await
        .assert_redirect_to("/login");
    app.post("/admin/posts")
        .form([
            ("title", "Baru"),
            ("content", "<p>Konten</p>"),
            ("category_id", &category.id.to_string()),
        ])
        .await
        .assert_redirect_to("/login");
    app.get(format!("/admin/posts/{}/edit", post.id))
        .await
        .assert_redirect_to("/login");
    app.put(format!("/admin/posts/{}", post.id))
        .form([
            ("title", "Ubah"),
            ("content", "<p>Ubah</p>"),
            ("category_id", &category.id.to_string()),
        ])
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/admin/posts/{}", post.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_crud_posts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let tech = create!(Category {
        category_name: "Teknologi",
    })
    .await?;
    let tutorial = create!(Category {
        category_name: "Tutorial",
    })
    .await?;

    app.get("/admin/posts/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Posts/Create")
        .has_count("categories", 2);

    let tech_id = tech.id.to_string();
    app.post("/admin/posts")
        .acting_as(&user)
        .form([
            ("title", "Belajar Laravel for Rust"),
            ("content", "<h2>Pendahuluan</h2><p>Artikel <strong>WYSIWYG</strong>.</p>"),
            ("category_id", tech_id.as_str()),
        ])
        .await
        .assert_redirect_to("/admin/posts");

    let created = Post::first_where(Post::title.eq("Belajar Laravel for Rust"))
        .await?
        .expect("post should be created");

    app.get("/admin/posts")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Posts/Index")
        .has_count("posts", 1)
        .equals("posts.0.title", "Belajar Laravel for Rust")
        .equals("posts.0.category.category_name", "Teknologi");

    app.get(format!("/admin/posts/{}/edit", created.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Posts/Edit")
        .equals("post.title", "Belajar Laravel for Rust")
        .has_count("categories", 2);

    let tutorial_id = tutorial.id.to_string();
    app.put(format!("/admin/posts/{}", created.id))
        .acting_as(&user)
        .form([
            ("title", "Belajar Laravel for Rust & Svelte 5"),
            ("content", "<p>Konten diperbarui</p>"),
            ("category_id", tutorial_id.as_str()),
        ])
        .await
        .assert_redirect_to("/admin/posts");

    let updated = Post::find(created.id).await?.expect("post exists");
    assert_eq!(updated.title, "Belajar Laravel for Rust & Svelte 5");
    assert_eq!(updated.category_id, tutorial.id);
    assert_eq!(updated.content, "<p>Konten diperbarui</p>");

    app.delete(format!("/admin/posts/{}", created.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/posts");

    assert!(Post::find(created.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn post_validation_rejects_invalid_fields(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/posts")
        .acting_as(&user)
        .form([("title", ""), ("content", ""), ("category_id", "999999")])
        .await
        .assert_invalid(&["title", "content", "category_id"]);

    Ok(())
}
