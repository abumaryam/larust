use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_table("categories").await? {
        tx.schema()
            .create("categories", |table| {
                table.id();
                table.string("category_name");
            })
            .await?;
    } else if !tx.schema().has_column("categories", "category_name").await? {
        tx.schema()
            .alter("categories", |table| {
                table.string("category_name");
            })
            .await?;
    }

    Ok(())
}
