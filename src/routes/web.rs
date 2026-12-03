use laravel::prelude::*;

use crate::http::handlers::recruiters;

pub fn routes(route: &mut Router) {
    route.get("/", recruiters::index);
    route.get("/recruiters/{recruiter}", recruiters::show);
    route.fallback(async || laravel::abort(404));
}
