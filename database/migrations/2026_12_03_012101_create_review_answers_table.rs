use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("review_answers", |table| {
            table.foreign_id("review_id").constrained();
            table.foreign_id("criterion_id").constrained();
            table.boolean("answer");
            table.primary(["review_id", "criterion_id"]);
        })
        .await
}
