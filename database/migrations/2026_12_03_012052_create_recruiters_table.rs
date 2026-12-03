use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("recruiters", |table| {
            table.id();
            table.string("telegram_username").length(32).unique();
            table.timestamp("created_at").use_current();
        })
        .await
}
