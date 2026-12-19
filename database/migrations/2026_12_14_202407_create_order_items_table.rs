use laravel::db::Transaction;

// Class 25: order_items table — প্রতিটা product-এর snapshot নাম ও দাম,
// যাতে পরে দাম বদলালেও পুরনো order-এর হিসাব না বদলায়।
// product_id nullable + null_on_delete: product মুছলেও order-এর লাইন থাকে।
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("order_items", |table| {
            table.id();
            table.foreign_id("order_id").constrained().cascade_on_delete();
            table
                .foreign_id("product_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table.string("product_name");
            table.big_integer("price");
            table.big_integer("quantity");
            table.timestamps();
        })
        .await
}
