use laravel::model::model;
use laravel::time::Timestamp;

// Class 25: OrderItem model — product_name ও price order-এর সময়ের snapshot।
#[model]
pub struct OrderItem {
    pub id: i64,
    pub order_id: i64,
    #[default]
    pub product_id: Option<i64>,
    pub product_name: String,
    pub price: i64,
    pub quantity: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
