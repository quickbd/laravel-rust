use laravel::model::model;
use laravel::time::Timestamp;

// Class 25: Coupon model — ছাড়ের নিয়ম database-এ, হিসাব server-এ।
#[model]
pub struct Coupon {
    pub id: i64,
    pub code: String,
    pub discount_type: String,
    pub discount_value: i64,
    #[default]
    pub min_subtotal: i64,
    #[default]
    pub max_discount: Option<i64>,
    #[default]
    pub is_active: bool,
    #[default]
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
