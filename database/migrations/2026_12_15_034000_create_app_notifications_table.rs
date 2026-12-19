use laravel::db::Transaction;

// Class 29: app_notifications — app-এর ভেতরের notification (ঘণ্টা চিহ্নের তালিকা)।
// Framework-এর notification channel mail/SMS/Slack; database channel নেই,
// তাই এই table আমাদের নিজের — job এখানে row বসায়, page পড়ে দেখায়।
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("app_notifications", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("kind");
            table.string("title");
            table.text("body");
            table.string("url").nullable();
            table.timestamp("read_at").nullable();
            table.timestamps();
        })
        .await
}
