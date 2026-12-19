use laravel::db::Transaction;

// Class 25: orders table — ক্রেতার তথ্যের snapshot আর server-এর হিসাব।
// সব টাকা integer টাকায়: total = subtotal - discount + delivery_charge।
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("customer_name");
            table.string("phone");
            table.text("address");
            table.big_integer("subtotal");
            table.big_integer("discount").default(0);
            table.big_integer("delivery_charge").default(0);
            table.big_integer("total");
            table.string("coupon_code").nullable();
            table.string("status").default("pending");
            table.timestamps();
        })
        .await
}
