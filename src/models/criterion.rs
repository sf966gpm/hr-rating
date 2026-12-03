use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};

use crate::models::{Review, ReviewAnswer};

#[model]
pub struct Criterion {
    pub id: i64,
    pub name: String,
    pub question: String,
    pub penalty: i16,
    #[default]
    pub archived: bool,

    #[belongs_to_many]
    pub reviews: BelongsToMany<Review, ReviewAnswer>,
}

#[factory(Criterion)]
pub struct CriterionFactory;

impl CriterionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Criterion> {
        create!(Criterion {
            name: fake.unique().word(),
            question: fake.sentence(),
            penalty: fake.number(0..=100) as i16,
        })
    }
}
