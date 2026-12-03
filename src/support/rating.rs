use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RatingCategory {
    Excellent,
    Good,
    Satisfactory,
    Blacklist,
}

pub fn review_score(answers: impl IntoIterator<Item = (bool, i16)>) -> u8 {
    let penalty: i32 = answers
        .into_iter()
        .filter_map(|(answer, penalty)| (!answer).then_some(i32::from(penalty)))
        .sum();

    (100 - penalty).clamp(0, 100) as u8
}

pub fn overall_rating(scores: impl IntoIterator<Item = u8>) -> Option<f64> {
    let (sum, count) = scores.into_iter().fold((0_u64, 0_u64), |(sum, count), score| {
        (sum + u64::from(score), count + 1)
    });

    (count > 0).then(|| sum as f64 / count as f64)
}

pub fn rounded_rating(rating: f64) -> f64 {
    (rating * 10.0).round() / 10.0
}

pub fn category(rating: f64) -> RatingCategory {
    match rating {
        80.0..=100.0 => RatingCategory::Excellent,
        60.0..80.0 => RatingCategory::Good,
        40.0..60.0 => RatingCategory::Satisfactory,
        _ => RatingCategory::Blacklist,
    }
}
