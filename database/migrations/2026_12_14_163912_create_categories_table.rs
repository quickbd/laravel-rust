use laravel::db::Transaction;

// Class 14: categories table — product-এর বিভাগ রাখার জায়গা।
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name");
            table.timestamps();
        })
        .await
}
