use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};

use crate::models::Category;

#[model]
pub struct Post {
    pub id: u64,
    pub category_id: u64,
    pub title: String,
    pub content: String,

    #[belongs_to]
    pub category: BelongsTo<Category>,
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
            category: Category::factory(),
            title: fake.sentence(),
            content: fake.paragraph(),
        })
    }
}
