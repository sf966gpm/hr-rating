use app::models::{Criterion, Recruiter, Review};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn first_review_creates_recruiter_and_preserves_answers(app: Application) -> laravel::Result<()> {
    let communication = create!(Criterion {
        name: "Communication",
        question: "Was communication clear?",
        penalty: 20,
    })
    .await?;
    let feedback = create!(Criterion {
        name: "Feedback",
        question: "Was feedback provided?",
        penalty: 30,
    })
    .await?;

    let response = app
        .post("/reviews")
        .json(json!({
            "telegram_username": "@User_Name",
            "date": "2020-01-15",
            "comment": "Interview feedback",
            "answers": [
                { "criterion_id": communication.id, "answer": true },
                { "criterion_id": feedback.id, "answer": false }
            ]
        }))
        .await;
    response.assert_redirect();

    let recruiter = Recruiter::query().first().await?.expect("recruiter was saved");
    response.assert_redirect_to(format!("/recruiters/{}", recruiter.id));
    let review = Review::query().first().await?.expect("review was saved");
    app.assert_database_count("recruiters", 1).await;
    app.assert_database_count("reviews", 1).await;
    app.assert_database_count("review_answers", 2).await;
    app.assert_database_has(
        "recruiters",
        json!({
            "id": recruiter.id,
            "telegram_username": "user_name",
        }),
    )
    .await;
    app.assert_database_has(
        "reviews",
        json!({
            "id": review.id,
            "recruiter_id": recruiter.id,
            "date": "2020-01-15",
            "comment": "Interview feedback",
        }),
    )
    .await;
    for (criterion_id, answer) in [(communication.id, true), (feedback.id, false)] {
        app.assert_database_has(
            "review_answers",
            json!({
                "review_id": review.id,
                "criterion_id": criterion_id,
                "answer": answer,
            }),
        )
        .await;
    }

    app.get(format!("/recruiters/{}", recruiter.id))
        .await
        .assert_inertia()
        .component("Recruiters/Show")
        .equals("recruiter.telegram_username", "user_name")
        .equals("recruiter.review_count", 1)
        .equals("recruiter.rating", 70.0)
        .equals("recruiter.reviews.0.rating", 70);

    Ok(())
}
