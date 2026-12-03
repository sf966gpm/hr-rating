use std::collections::HashSet;

use laravel::model::{create, joined};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, invalid};

use crate::http::handlers::recruiters;
use crate::models::{Criterion, Recruiter, Review, ReviewAnswer};

#[laravel::input]
#[validate(anyone)]
pub struct StoreReview {
    #[validate(required, max_length(33))]
    pub telegram_username: String,
    #[validate(required, today_or_before)]
    pub date: laravel::time::civil::Date,
    #[validate(required)]
    pub comment: String,
    #[validate(required, max_items(100))]
    pub answers: Vec<StoreReviewAnswer>,
}

#[laravel::input]
pub struct StoreReviewAnswer {
    #[validate(required, min_value(1))]
    pub criterion_id: i64,
    #[validate(required)]
    pub answer: bool,
}

pub async fn store(Valid(mut input): Valid<StoreReview>) -> laravel::Result<Redirect> {
    let telegram_username = input.telegram_username.trim().trim_start_matches('@').to_lowercase();
    if !(4..=32).contains(&telegram_username.len())
        || !telegram_username
            .bytes()
            .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit() || character == b'_')
    {
        invalid!(telegram_username => "Введите корректный Telegram username длиной от 4 до 32 символов.");
    }
    input.telegram_username = telegram_username;

    let criteria = Criterion::query()
        .filter(Criterion::archived.eq(false))
        .order_by(Criterion::id.asc())
        .get()
        .await?;

    let mut errors = InvalidInput::new();
    if criteria.is_empty() {
        errors.add("answers", "Справочник критериев не заполнен.");
    } else {
        let submitted_ids: Vec<_> = input.answers.iter().map(|item| item.criterion_id).collect();
        let submitted_set: HashSet<_> = submitted_ids.iter().copied().collect();
        let expected_set: HashSet<_> = criteria.iter().map(|criterion| criterion.id).collect();

        if submitted_set.len() != submitted_ids.len() {
            errors.add("answers", "Нельзя указывать несколько ответов для одного критерия.");
        }
        if submitted_set != expected_set {
            errors.add("answers", "Необходимо ответить на все актуальные критерии.");
        }
    }

    if !errors.is_empty() {
        return Err(errors.into());
    }

    let recruiter = laravel::db::transaction(async |_| {
        let recruiter = match Recruiter::query()
            .filter(Recruiter::telegram_username.eq(&input.telegram_username))
            .first()
            .await?
        {
            Some(recruiter) => recruiter,
            None => {
                create!(Recruiter {
                    telegram_username: input.telegram_username.clone(),
                })
                .await?
            }
        };

        let review = create!(Review {
            recruiter: &recruiter,
            date: input.date,
            comment: input.comment.clone(),
        })
        .await?;

        for criterion in &criteria {
            let answer = input
                .answers
                .iter()
                .find(|item| item.criterion_id == criterion.id)
                .expect("answers were checked against the complete criterion list");

            review
                .criteria()
                .attach((criterion, joined!(ReviewAnswer { answer: answer.answer })))
                .await?;
        }

        Ok(recruiter)
    })
    .await?;

    Ok(redirect!(recruiters::show, &recruiter))
}
