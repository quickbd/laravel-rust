use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::OrderItem;

// Class 25: Order model — একটা order, তার অনেক item।
// customer_name/phone/address checkout-এর snapshot; টাকা integer টাকায়।
#[model]
pub struct Order {
    pub id: i64,
    pub user_id: i64,
    pub customer_name: String,
    pub phone: String,
    pub address: String,
    pub subtotal: i64,
    #[default]
    pub discount: i64,
    #[default]
    pub delivery_charge: i64,
    pub total: i64,
    #[default]
    pub coupon_code: Option<String>,
    #[default]
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub items: HasMany<OrderItem>,
}
