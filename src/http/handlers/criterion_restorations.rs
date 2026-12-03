use laravel::model::update;
use laravel::prelude::*;

use crate::models::Criterion;

pub async fn store(mut criterion: Criterion) -> laravel::Result<Redirect> {
    if criterion.archived {
        update!(criterion { archived: false }).await?;
    }

    Ok(Redirect::back())
}
