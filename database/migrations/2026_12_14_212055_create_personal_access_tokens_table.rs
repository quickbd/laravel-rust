use laravel::db::Transaction;

// Class 28: personal_access_tokens — API token-এর hash থাকে, আসল token নয়।
// abilities: "read" সবার, admin-এর token-এ "read,admin"।
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("personal_access_tokens", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("token_hash").unique();
            table.string("abilities").default("read");
            table.timestamp("last_used_at").nullable();
            table.timestamp("expires_at").nullable();
            table.timestamps();
        })
        .await
}
