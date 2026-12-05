use laravel::inertia::{self, Page, props};

use crate::models::{Category, Post};

#[laravel::auth::page(home)]
pub async fn show() -> laravel::Result<Page> {
    let posts_count = Post::query().count().await?;
    let categories_count = Category::query().count().await?;

    Ok(inertia::render(
        "Admin/Dashboard",
        props! {
            postsCount => posts_count,
            categoriesCount => categories_count,
        },
    ))
}
