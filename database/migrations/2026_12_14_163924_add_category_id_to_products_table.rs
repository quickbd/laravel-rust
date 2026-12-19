use laravel::db::Transaction;

// Class 14: products-এ category_id foreign key।
// nullable — পুরনো product-এর category নাও থাকতে পারে।
// null_on_delete — category মুছলে product মুছবে না, category_id খালি হবে।
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("products", |table| {
            table
                .foreign_id("category_id")
                .nullable()
                .constrained()
                .null_on_delete();
        })
        .await
}
