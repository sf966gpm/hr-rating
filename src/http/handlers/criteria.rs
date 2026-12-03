use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::Criterion;

#[derive(Serialize)]
struct CriterionRow {
    id: i64,
    name: String,
    question: String,
    penalty: i16,
    archived: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct SaveCriterion {
    #[validate(
        required.message("Укажите название критерия."),
        max_length(100).message("Название критерия не должно превышать 100 символов.")
    )]
    pub name: String,
    #[validate(required.message("Укажите вопрос критерия."))]
    pub question: String,
    #[validate(
        required.message("Укажите размер штрафа."),
        min_value(0).message("Штраф не может быть меньше 0."),
        max_value(100).message("Штраф не может быть больше 100.")
    )]
    pub penalty: i16,
}

pub async fn index() -> laravel::Result<Page> {
    let criteria = Criterion::query().order_by(Criterion::id.asc()).get().await?;
    let rows = criteria
        .into_iter()
        .map(|criterion| CriterionRow {
            id: criterion.id,
            name: criterion.name,
            question: criterion.question,
            penalty: criterion.penalty,
            archived: criterion.archived,
        })
        .collect::<Vec<_>>();

    Ok(inertia::render("Criteria/Index", props! { criteria => rows }))
}

pub async fn store(Valid(input): Valid<SaveCriterion>) -> laravel::Result<Redirect> {
    let name = input.name.trim().to_owned();
    let question = input.question.trim().to_owned();
    ensure_unique_name(&name, None).await?;

    create!(Criterion {
        name,
        question,
        penalty: input.penalty
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn update(mut criterion: Criterion, Valid(input): Valid<SaveCriterion>) -> laravel::Result<Redirect> {
    let name = input.name.trim().to_owned();
    let question = input.question.trim().to_owned();
    ensure_unique_name(&name, Some(criterion.id)).await?;

    update!(criterion {
        name,
        question,
        penalty: input.penalty
    })
    .await?;

    Ok(Redirect::back())
}

async fn ensure_unique_name(name: &str, except_id: Option<i64>) -> laravel::Result<()> {
    let mut query = Criterion::query().filter(db::raw!("lower(name) = lower({name})"));
    if let Some(id) = except_id {
        query = query.filter(Criterion::id.ne(id));
    }

    if query.exists().await? {
        invalid!(name => "Критерий с таким названием уже существует.");
    }

    Ok(())
}
