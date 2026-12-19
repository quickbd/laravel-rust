use laravel::db::Transaction;

// Class 33: performance index — index মানে বইয়ের সূচিপত্র।
// Shop page category আর দাম দিয়ে খোঁজে, customer নিজের order দেখে,
// order page-এ item লাগে — এই খোঁজাগুলোতেই index।
// নামের মাঝখানে খোঁজা (LIKE %shoe%) index পায় না, সেটা video-তে দেখানো।
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("products", |table| {
            table.index("category_id");
            table.index("price");
        })
        .await?;
    tx.schema()
        .alter("orders", |table| {
            table.index(["user_id", "status"]);
        })
        .await?;
    tx.schema()
        .alter("order_items", |table| {
            table.index("order_id");
        })
        .await
}
