use laravel::model::{Faker, IntoCreate, create, factory, model};

#[model]
pub struct Category {
    pub id: u64,
    pub category_name: String,
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        create!(Category {
            category_name: fake.words(2),
        })
    }
}
