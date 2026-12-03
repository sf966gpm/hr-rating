use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Review;

#[model]
pub struct Recruiter {
    pub id: i64,
    pub telegram_username: String,
    pub created_at: Timestamp,

    #[has_many]
    pub reviews: HasMany<Review>,
}

#[factory(Recruiter)]
pub struct RecruiterFactory;

impl RecruiterFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Recruiter> {
        create!(Recruiter {
            telegram_username: format!("hr{}", fake.unique().alphanumeric(16)).to_lowercase(),
        })
    }
}
