use laravel::prelude::*;

use crate::http::handlers::{recruiters, reviews};

pub fn routes(route: &mut Router) {
    route.get("/", recruiters::index);
    route.get("/recruiters/{recruiter}", recruiters::show);
    route.post("/reviews", reviews::store);
    route.fallback(async || laravel::abort(404));
}
