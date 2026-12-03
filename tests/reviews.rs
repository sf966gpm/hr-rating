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

#[laravel::test]
async fn repeated_review_reuses_recruiter_and_averages_history(app: Application) -> laravel::Result<()> {
    let criterion = create!(Criterion {
        name: "Feedback",
        question: "Feedback?",
        penalty: 25
    })
    .await?;
    for (username, comment, answer) in [
        ("user_name", "First interview", false),
        ("@USER_NAME", "Second interview", true),
    ] {
        app.post("/reviews")
            .json(json!({
                "telegram_username": username, "date": "2020-01-15", "comment": comment,
                "answers": [{"criterion_id": criterion.id, "answer": answer}]
            }))
            .await
            .assert_redirect();
    }
    let recruiter = Recruiter::query().first().await?.unwrap();
    app.assert_database_count("recruiters", 1).await;
    app.assert_database_count("reviews", 2).await;
    app.assert_database_count("review_answers", 2).await;
    for comment in ["First interview", "Second interview"] {
        app.assert_database_has(
            "reviews",
            json!({
                "recruiter_id": recruiter.id, "date": "2020-01-15", "comment": comment
            }),
        )
        .await;
    }
    app.get(format!("/recruiters/{}", recruiter.id))
        .await
        .assert_inertia()
        .equals("recruiter.review_count", 2)
        .equals("recruiter.rating", 87.5)
        .equals("recruiter.category", "excellent")
        .equals("recruiter.reviews.0.rating", 100)
        .equals("recruiter.reviews.1.rating", 75);
    Ok(())
}

#[laravel::test]
async fn invalid_answer_sets_never_persist_partial_reviews(app: Application) -> laravel::Result<()> {
    let first = create!(Criterion {
        name: "First",
        question: "First?",
        penalty: 10
    })
    .await?;
    let second = create!(Criterion {
        name: "Second",
        question: "Second?",
        penalty: 20
    })
    .await?;
    let archived = create!(Criterion {
        name: "Archived",
        question: "Archived?",
        penalty: 30,
        archived: true
    })
    .await?;
    let missing_id = archived.id + 1000;
    let cases = [
        vec![first.id],
        vec![first.id, second.id, first.id],
        vec![first.id, second.id, archived.id],
        vec![first.id, second.id, missing_id],
    ];
    for existing in [false, true] {
        if existing {
            create!(Recruiter {
                telegram_username: "user_name"
            })
            .await?;
        }
        for ids in &cases {
            let answers: Vec<_> = ids
                .iter()
                .map(|id| json!({"criterion_id": id, "answer": true}))
                .collect();
            app.post("/reviews")
                .json(json!({
                    "telegram_username": "user_name", "date": "2020-01-15",
                    "comment": "Invalid answers", "answers": answers
                }))
                .await
                .assert_invalid(&["answers"]);
            app.assert_database_count("recruiters", if existing { 1 } else { 0 })
                .await;
            app.assert_database_count("reviews", 0).await;
            app.assert_database_count("review_answers", 0).await;
        }
    }
    Ok(())
}

#[laravel::test]
async fn archiving_criterion_preserves_history_and_excludes_new_answers(app: Application) -> laravel::Result<()> {
    let archived = create!(Criterion {
        name: "Feedback",
        question: "Feedback?",
        penalty: 30
    })
    .await?;
    let active = create!(Criterion {
        name: "Communication",
        question: "Communication?",
        penalty: 10
    })
    .await?;
    app.post("/reviews")
        .json(json!({
            "telegram_username": "user_name", "date": "2020-01-15", "comment": "Before archive",
            "answers": [
                {"criterion_id": archived.id, "answer": false},
                {"criterion_id": active.id, "answer": true}
            ]
        }))
        .await
        .assert_redirect();
    let recruiter = Recruiter::query().first().await?.unwrap();
    let review = Review::query().first().await?.unwrap();
    app.post(format!("/criteria/{}/archive", archived.id))
        .await
        .assert_redirect();
    app.assert_database_has("criteria", json!({"id": archived.id, "archived": true}))
        .await;
    app.get("/reviews/create")
        .await
        .assert_inertia()
        .equals("criteria.0.id", active.id)
        .missing("criteria.1");
    app.assert_database_has(
        "review_answers",
        json!({
            "review_id": review.id, "criterion_id": archived.id, "answer": false
        }),
    )
    .await;
    app.get(format!("/recruiters/{}", recruiter.id))
        .await
        .assert_inertia()
        .equals("recruiter.rating", 70.0)
        .equals("recruiter.reviews.0.rating", 70)
        .equals("recruiter.reviews.0.comment", "Before archive");
    app.post("/reviews")
        .json(json!({
            "telegram_username": "user_name", "date": "2020-01-16", "comment": "After archive",
            "answers": [{"criterion_id": active.id, "answer": true}]
        }))
        .await
        .assert_redirect();
    app.assert_database_count("reviews", 2).await;
    app.assert_database_count("review_answers", 3).await;
    Ok(())
}
