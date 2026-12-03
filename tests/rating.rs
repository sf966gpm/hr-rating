use app::support::rating::{self, RatingCategory};

#[test]
fn penalties_apply_only_to_negative_answers_and_score_stops_at_zero() {
    assert_eq!(rating::review_score([(true, 30), (true, 80)]), 100);
    assert_eq!(rating::review_score([(false, 30), (true, 80)]), 70);
    assert_eq!(rating::review_score([(false, 30), (false, 20)]), 50);
    assert_eq!(rating::review_score([(false, 40), (false, 60)]), 0);
    assert_eq!(rating::review_score([(false, 80), (false, 60)]), 0);
}

#[test]
fn overall_rating_is_an_arithmetic_mean_or_absent_for_empty_history() {
    assert_eq!(rating::overall_rating([]), None);
    assert_eq!(rating::overall_rating([100, 75]), Some(87.5));
    assert_eq!(rating::overall_rating([0, 60, 90]), Some(50.0));
    assert_eq!(rating::rounded_rating(87.54), 87.5);
    assert_eq!(rating::rounded_rating(87.56), 87.6);
}

#[test]
fn categories_use_unrounded_rating_at_each_boundary() {
    for (value, expected) in [
        (0.0, RatingCategory::Blacklist),
        (39.99, RatingCategory::Blacklist),
        (40.0, RatingCategory::Satisfactory),
        (59.99, RatingCategory::Satisfactory),
        (60.0, RatingCategory::Good),
        (79.99, RatingCategory::Good),
        (80.0, RatingCategory::Excellent),
        (100.0, RatingCategory::Excellent),
    ] {
        assert_eq!(rating::category(value), expected, "rating {value}");
    }
    assert_eq!(rating::rounded_rating(79.99), 80.0);
    assert_eq!(rating::category(79.99), RatingCategory::Good);
}
