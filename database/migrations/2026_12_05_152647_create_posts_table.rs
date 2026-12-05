use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_table("posts").await? {
        tx.schema()
            .create("posts", |table| {
                table.id();
                table.string("title");
                table.text("content");
                table
                    .foreign_id("category_id")
                    .constrained()
                    .cascade_on_delete();
            })
            .await?;
    }

    Ok(())
}
