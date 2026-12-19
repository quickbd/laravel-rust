use laravel::model::model;
use laravel::time::Timestamp;

// Class 29: AppNotification model — কার জন্য, কী খবর, পড়া হয়েছে কিনা।
// read_at খালি মানে unread; পড়লে সেখানে সময় বসে।
#[model(table = "app_notifications")]
pub struct AppNotification {
    pub id: i64,
    pub user_id: i64,
    pub kind: String,
    pub title: String,
    pub body: String,
    #[default]
    pub url: Option<String>,
    #[default]
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
