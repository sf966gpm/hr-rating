use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Recruiter, Review};
use crate::support::rating::{self, RatingCategory};

#[laravel::query]
pub struct RecruiterFilters {
    pub search: Option<String>,
    pub category: Option<String>,
    pub sort: Option<String>,
    pub direction: Option<String>,
}

#[derive(Serialize)]
struct RecruiterRow {
    id: i64,
    telegram_username: String,
    rating: Option<f64>,
    category: Option<RatingCategory>,
    review_count: usize,
    last_review_date: Option<laravel::time::civil::Date>,
}

#[derive(Serialize)]
struct CategoryCount {
    category: RatingCategory,
    count: usize,
    share: f64,
}

#[derive(Serialize)]
struct MonthRating {
    month: String,
    average: Option<f64>,
}

#[derive(Serialize)]
struct RecruiterStats {
    recruiter_count: usize,
    average_rating: Option<f64>,
    review_count: usize,
    blacklist_count: usize,
}

#[derive(Serialize)]
struct RecruiterProfile {
    id: i64,
    telegram_username: String,
    created_at: laravel::time::Timestamp,
    rating: Option<f64>,
    category: Option<RatingCategory>,
    review_count: usize,
    last_review_date: Option<laravel::time::civil::Date>,
    reviews: Vec<ReviewDetails>,
}

#[derive(Serialize)]
struct ReviewDetails {
    id: i64,
    date: laravel::time::civil::Date,
    rating: u8,
    category: RatingCategory,
    comment: String,
    answers: Vec<AnswerDetails>,
}

#[derive(Serialize)]
struct AnswerDetails {
    criterion_id: i64,
    name: String,
    question: String,
    answer: bool,
    penalty: i16,
    applied_penalty: i16,
}

struct RecruiterData {
    row: RecruiterRow,
    review_scores: Vec<(laravel::time::civil::Date, u8)>,
}

pub async fn show(recruiter: Recruiter) -> laravel::Result<Page> {
    let mut recruiter = recruiter;
    recruiter.load(Recruiter::reviews.with(Review::criteria)).await?;

    let mut reviews = recruiter
        .reviews
        .iter()
        .map(|review| {
            let answers = review
                .criteria
                .iter()
                .map(|criterion| {
                    let answer = criterion.join.answer;
                    AnswerDetails {
                        criterion_id: criterion.id,
                        name: criterion.name.clone(),
                        question: criterion.question.clone(),
                        answer,
                        penalty: criterion.penalty,
                        applied_penalty: if answer { 0 } else { criterion.penalty },
                    }
                })
                .collect::<Vec<_>>();
            let rating = rating::review_score(answers.iter().map(|answer| (answer.answer, answer.penalty)));

            ReviewDetails {
                id: review.id,
                date: review.date,
                rating,
                category: rating::category(f64::from(rating)),
                comment: review.comment.clone(),
                answers,
            }
        })
        .collect::<Vec<_>>();

    reviews.sort_by(|left, right| right.date.cmp(&left.date).then_with(|| right.id.cmp(&left.id)));
    let rating = rating::overall_rating(reviews.iter().map(|review| review.rating));
    let last_review_date = reviews.first().map(|review| review.date);
    let profile = RecruiterProfile {
        id: recruiter.id,
        telegram_username: recruiter.telegram_username,
        created_at: recruiter.created_at,
        rating,
        category: rating.map(rating::category),
        review_count: reviews.len(),
        last_review_date,
        reviews,
    };

    Ok(inertia::render("Recruiters/Show", props! { recruiter => profile }))
}

pub async fn index(Query(filters): Query<RecruiterFilters>) -> laravel::Result<Page> {
    let recruiters = Recruiter::query()
        .with(Recruiter::reviews.with(Review::criteria))
        .order_by(Recruiter::id.desc())
        .get()
        .await?;

    let mut data = recruiters
        .into_iter()
        .map(|recruiter| {
            let review_scores: Vec<_> = recruiter
                .reviews
                .iter()
                .map(|review| {
                    let answers = review
                        .criteria
                        .iter()
                        .map(|criterion| (criterion.join.answer, criterion.penalty));

                    (review.date, rating::review_score(answers))
                })
                .collect();

            let average = rating::overall_rating(review_scores.iter().map(|(_, score)| *score));
            let last_review_date = review_scores.iter().map(|(date, _)| *date).max();
            let category = average.map(rating::category);

            RecruiterData {
                row: RecruiterRow {
                    id: recruiter.id,
                    telegram_username: recruiter.telegram_username,
                    rating: average,
                    category,
                    review_count: review_scores.len(),
                    last_review_date,
                },
                review_scores,
            }
        })
        .collect::<Vec<_>>();

    let stats = stats(&data);
    let category_counts = category_counts(&data);
    let monthly_ratings = monthly_ratings(&data);
    let search = filters.search.unwrap_or_default();
    let normalized_search = search.trim().trim_start_matches('@').to_lowercase();
    let category_filter = filters.category.as_deref().and_then(parse_category);

    data.retain(|item| {
        let matches_search =
            normalized_search.is_empty() || item.row.telegram_username.to_lowercase().contains(&normalized_search);
        let matches_category = category_filter.is_none_or(|category| item.row.category == Some(category));

        matches_search && matches_category
    });

    let sort = filters.sort.as_deref().unwrap_or("last_review");
    let descending = filters.direction.as_deref() != Some("asc");
    data.sort_by(|left, right| {
        let ordering = match sort {
            "telegram" => left.row.telegram_username.cmp(&right.row.telegram_username),
            "rating" => left
                .row
                .rating
                .partial_cmp(&right.row.rating)
                .unwrap_or(std::cmp::Ordering::Equal),
            "count" => left.row.review_count.cmp(&right.row.review_count),
            _ => left.row.last_review_date.cmp(&right.row.last_review_date),
        };
        let ordering = if descending { ordering.reverse() } else { ordering };
        ordering.then_with(|| left.row.id.cmp(&right.row.id))
    });

    let rows = data.into_iter().map(|item| item.row).collect::<Vec<_>>();

    Ok(inertia::render(
        "Welcome",
        props! {
            recruiters => rows,
            stats,
            category_counts,
            monthly_ratings,
            search,
            category => filters.category,
            sort => filters.sort,
            direction => filters.direction,
        },
    ))
}

fn stats(data: &[RecruiterData]) -> RecruiterStats {
    let ratings = data.iter().filter_map(|item| item.row.rating).collect::<Vec<_>>();

    RecruiterStats {
        recruiter_count: data.len(),
        average_rating: (!ratings.is_empty()).then(|| ratings.iter().sum::<f64>() / ratings.len() as f64),
        review_count: data.iter().map(|item| item.row.review_count).sum(),
        blacklist_count: data
            .iter()
            .filter(|item| item.row.category == Some(RatingCategory::Blacklist))
            .count(),
    }
}

fn category_counts(data: &[RecruiterData]) -> Vec<CategoryCount> {
    let categories = [
        RatingCategory::Excellent,
        RatingCategory::Good,
        RatingCategory::Satisfactory,
        RatingCategory::Blacklist,
    ];
    let rated_count = data.iter().filter(|item| item.row.category.is_some()).count();

    categories
        .into_iter()
        .map(|category| {
            let count = data.iter().filter(|item| item.row.category == Some(category)).count();
            let share = if rated_count == 0 {
                0.0
            } else {
                count as f64 / rated_count as f64
            };

            CategoryCount { category, count, share }
        })
        .collect()
}

fn monthly_ratings(data: &[RecruiterData]) -> Vec<MonthRating> {
    let today = laravel::time::today();
    let mut year = today.year();
    let mut month = today.month();
    let mut months = Vec::with_capacity(6);

    for _ in 0..6 {
        months.push((year, month));
        if month == 1 {
            year -= 1;
            month = 12;
        } else {
            month -= 1;
        }
    }
    months.reverse();

    let mut scores_by_month: HashMap<(i16, i8), Vec<u8>> = HashMap::new();
    for item in data {
        for (date, score) in &item.review_scores {
            scores_by_month
                .entry((date.year(), date.month()))
                .or_default()
                .push(*score);
        }
    }

    months
        .into_iter()
        .map(|key| {
            let scores = scores_by_month.get(&key);
            let average = scores.and_then(|scores| rating::overall_rating(scores.iter().copied()));
            MonthRating {
                month: format!("{:04}-{:02}", key.0, key.1),
                average,
            }
        })
        .collect()
}

fn parse_category(value: &str) -> Option<RatingCategory> {
    match value {
        "excellent" => Some(RatingCategory::Excellent),
        "good" => Some(RatingCategory::Good),
        "satisfactory" => Some(RatingCategory::Satisfactory),
        "blacklist" => Some(RatingCategory::Blacklist),
        _ => None,
    }
}
