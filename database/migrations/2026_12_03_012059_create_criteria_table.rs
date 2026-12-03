use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("criteria", |table| {
            table.id();
            table.string("name").length(100);
            table.text("question");
            table.small_integer("penalty");
            table.boolean("archived").default(false);
            table.check(
                "criteria_penalty_range_check",
                col("penalty").ge(0) & col("penalty").le(100),
            );
        })
        .await?;

    tx.query("CREATE UNIQUE INDEX criteria_name_lower_unique ON criteria (lower(name))")
        .statement()
        .await?;

    Ok(())
}
