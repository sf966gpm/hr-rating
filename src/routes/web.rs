use laravel::prelude::*;

use crate::http::handlers::{criteria, criterion_archives, criterion_restorations, recruiters, reviews};

pub fn routes(route: &mut Router) {
    route.get("/", recruiters::index);
    route.get("/criteria", criteria::index);
    route.post("/criteria", criteria::store);
    route.put("/criteria/{criterion}", criteria::update);
    route.post("/criteria/{criterion}/archive", criterion_archives::store);
    route.post("/criteria/{criterion}/restoration", criterion_restorations::store);
    route.get("/recruiters/{recruiter}", recruiters::show);
    route.get("/reviews/create", reviews::create);
    route.post("/reviews", reviews::store);
    route.fallback(async || laravel::abort(404));
}
