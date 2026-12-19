use laravel::event::Event;

// Class 31: order status বদলালে সঙ্গে সঙ্গে খবর — broadcast event।
// দুটো private channel: orders.{order_id} (order page-এর জন্য) আর
// users.{user_id} (navigation-এর unread সংখ্যার জন্য)।
// Payload শুধু pub field দিয়ে তৈরি হয়; secret কিছু এখানে নেই।
#[derive(Event)]
#[event(broadcast(
    private = "orders.{order_id}",
    private = "users.{user_id}"
))]
pub struct OrderStatusChanged {
    pub order_id: i64,
    pub user_id: i64,
    pub status: String,
    pub status_label: String,
    pub total: i64,
    pub unread_count: u64,
}
