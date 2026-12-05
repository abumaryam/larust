use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::Category;

#[laravel::input(fills = Category)]
#[validate(authenticated)]
pub struct CategoryInput {
    #[validate(required, max_length(255))]
    pub category_name: String,
}

pub async fn index() -> laravel::Result<Page> {
    let categories = Category::query().order_by(Category::id.desc()).get().await?;

    Ok(inertia::render(
        "Admin/Categories/Index",
        props! { categories },
    ))
}

pub async fn store(Valid(form): Valid<CategoryInput>) -> laravel::Result<Redirect> {
    create!(Category { ..form }).await?;

    Ok(redirect!(index).with("status", "Kategori berhasil ditambahkan."))
}

pub async fn update(
    mut category: Category,
    Valid(form): Valid<CategoryInput>,
) -> laravel::Result<Redirect> {
    update!(category { ..form }).await?;

    Ok(redirect!(index).with("status", "Kategori berhasil diperbarui."))
}

pub async fn destroy(category: Category) -> laravel::Result<Redirect> {
    category.delete().await?;

    Ok(redirect!(index).with("status", "Kategori berhasil dihapus."))
}
