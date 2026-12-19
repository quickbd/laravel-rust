use laravel::db::Transaction;

// Class 25: coupons table — ছাড়ের code, percent নাকি fixed, শর্তসহ।
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("coupons", |table| {
            table.id();
            table.string("code").unique();
            table.string("discount_type");
            table.big_integer("discount_value");
            table.big_integer("min_subtotal").default(0);
            table.big_integer("max_discount").nullable();
            table.boolean("is_active").default(true);
            table.timestamp("expires_at").nullable();
            table.timestamps();
        })
        .await
}
