use laravel::db::Transaction;

// Class 18: product-এর ছবি file হিসেবে storage-এ থাকে,
// database-এ থাকে শুধু তার path (ঠিকানা)। ছবি না থাকলে null।
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("products", |table| {
            table.string("image_path").nullable();
        })
        .await
}
