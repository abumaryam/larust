use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Category, Post};

#[laravel::input(fills = Post)]
#[validate(authenticated)]
pub struct PostInput {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub content: String,
    #[validate(exists(Category::id))]
    pub category_id: u64,
}

pub async fn index() -> laravel::Result<Page> {
    let posts = Post::query()
        .with(Post::category)
        .order_by(Post::id.desc())
        .get()
        .await?;

    Ok(inertia::render("Admin/Posts/Index", props! { posts }))
}

pub async fn create() -> laravel::Result<Page> {
    let categories = Category::query()
        .order_by(Category::category_name.asc())
        .get()
        .await?;

    Ok(inertia::render("Admin/Posts/Create", props! { categories }))
}

pub async fn store(Valid(form): Valid<PostInput>) -> laravel::Result<Redirect> {
    create!(Post { ..form }).await?;

    Ok(redirect!(index).with("status", "Post berhasil ditambahkan."))
}

pub async fn edit(post: Post) -> laravel::Result<Page> {
    let categories = Category::query()
        .order_by(Category::category_name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Posts/Edit",
        props! { post, categories },
    ))
}

pub async fn update(mut post: Post, Valid(form): Valid<PostInput>) -> laravel::Result<Redirect> {
    update!(post { ..form }).await?;

    Ok(redirect!(index).with("status", "Post berhasil diperbarui."))
}

pub async fn destroy(post: Post) -> laravel::Result<Redirect> {
    post.delete().await?;

    Ok(redirect!(index).with("status", "Post berhasil dihapus."))
}
