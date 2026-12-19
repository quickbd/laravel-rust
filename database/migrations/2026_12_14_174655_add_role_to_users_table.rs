use laravel::db::Transaction;

// Class 17: users-এ role column। default "customer" —
// নতুন register মানেই customer, admin বানাতে হয় আলাদা করে।
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("role").default("customer");
        })
        .await
}
