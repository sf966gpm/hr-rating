use std::collections::HashSet;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, joined};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, invalid};
use serde::Serialize;

use crate::http::handlers::recruiters;
use crate::models::{Criterion, Recruiter, Review, ReviewAnswer};
use crate::support::rating::{self, RatingCategory};

#[derive(Serialize)]
struct ReviewCriterion {
    id: i64,
    name: String,
    question: String,
    penalty: i16,
}

#[derive(Serialize)]
struct RecruiterLookup {
    id: i64,
    telegram_username: String,
    rating: Option<f64>,
    category: Option<RatingCategory>,
    review_count: usize,
}

#[laravel::query]
pub struct CreateReviewQuery {
    pub telegram_username: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct StoreReview {
    #[validate(
        required.message("Укажите Telegram username."),
        max_length(33).message("Telegram username должен содержать от 4 до 32 символов после @.")
    )]
    pub telegram_username: String,
    #[validate(required.message("Укажите дату оценки."), today_or_before.message("Дата оценки не может быть в будущем."))]
    pub date: laravel::time::civil::Date,
    #[validate(required.message("Добавьте комментарий к оценке."))]
    pub comment: String,
    #[validate(required.message("Ответьте на все критерии."), max_items(100).message("Слишком много ответов."))]
    pub answers: Vec<StoreReviewAnswer>,
}

#[laravel::input]
pub struct StoreReviewAnswer {
    #[validate(required.message("Укажите критерий."), min_value(1).message("Некорректный критерий."))]
    pub criterion_id: i64,
    #[validate(required.message("Выберите ответ на критерий."))]
    pub answer: bool,
}

pub async fn create(Query(query): Query<CreateReviewQuery>) -> laravel::Result<Page> {
    let criteria = Criterion::query()
        .filter(Criterion::archived.eq(false))
        .order_by(Criterion::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|criterion| ReviewCriterion {
            id: criterion.id,
            name: criterion.name,
            question: criterion.question,
            penalty: criterion.penalty,
        })
        .collect::<Vec<_>>();

    let username = query
        .telegram_username
        .as_deref()
        .map(normalize_username)
        .filter(|username| is_valid_username(username));
    let lookup_complete = username.is_some();
    let lookup = if let Some(username) = &username {
        match Recruiter::query()
            .filter(Recruiter::telegram_username.eq(username))
            .with(Recruiter::reviews.with(Review::criteria))
            .first()
            .await?
        {
            Some(recruiter) => {
                let review_scores = recruiter
                    .reviews
                    .iter()
                    .map(|review| {
                        rating::review_score(
                            review
                                .criteria
                                .iter()
                                .map(|criterion| (criterion.join.answer, criterion.penalty)),
                        )
                    })
                    .collect::<Vec<_>>();
                let average = rating::overall_rating(review_scores.iter().copied());

                Some(RecruiterLookup {
                    id: recruiter.id,
                    telegram_username: recruiter.telegram_username,
                    rating: average,
                    category: average.map(rating::category),
                    review_count: review_scores.len(),
                })
            }
            None => None,
        }
    } else {
        None
    };

    Ok(inertia::render(
        "Reviews/Create",
        props! {
            criteria,
            lookup,
            lookup_complete,
            username => username.unwrap_or_default(),
        },
    ))
}

pub async fn store(Valid(mut input): Valid<StoreReview>) -> laravel::Result<Redirect> {
    let telegram_username = normalize_username(&input.telegram_username);
    if !is_valid_username(&telegram_username) {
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

    inertia::flash("toast", "Оценка сохранена")?;
    Ok(redirect!(recruiters::show, &recruiter))
}

fn normalize_username(username: &str) -> String {
    let trimmed = username.trim();
    trimmed.strip_prefix('@').unwrap_or(trimmed).to_lowercase()
}

fn is_valid_username(username: &str) -> bool {
    (4..=32).contains(&username.len())
        && username
            .bytes()
            .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit() || character == b'_')
}
