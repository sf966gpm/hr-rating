use laravel::model::{BelongsTo, BelongsToMany, Faker, IntoCreate, create, factory, join_row, model};
use laravel::prelude::ToSpan;
use laravel::time::civil::Date;

use crate::models::{Criterion, Recruiter};

#[model]
pub struct Review {
    pub id: i64,
    pub recruiter_id: i64,
    pub date: Date,
    pub comment: String,

    #[belongs_to]
    pub recruiter: BelongsTo<Recruiter>,
    #[belongs_to_many]
    pub criteria: BelongsToMany<Criterion, ReviewAnswer>,
}

#[factory(Review)]
pub struct ReviewFactory;

impl ReviewFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Review> {
        create!(Review {
            recruiter: Recruiter::factory(),
            date: fake.past_date(30_i32.days()),
            comment: fake.paragraph(),
        })
    }
}

#[join_row(table = "review_answers")]
pub struct ReviewAnswer {
    pub answer: bool,
}
