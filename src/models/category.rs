use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::Product;

// Class 14: Category model — একটা category-র অনেক product থাকতে পারে।
#[model]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub products: HasMany<Product>,
}
