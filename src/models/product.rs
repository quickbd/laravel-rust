use laravel::auth::policy;
use laravel::model::{BelongsTo, model};

use crate::models::User;
use laravel::time::Timestamp;

use crate::models::Category;

// Class 12: Product model — products table-এর প্রতিনিধি।
// Class 14: category_id foreign key + belongs_to relationship।
// category_id nullable, তাই BelongsTo<Option<Category>>।
#[model]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub price: i64,
    #[default]
    pub stock: i64,
    #[default]
    pub category_id: Option<i64>,
    // Class 18: ছবির path, যেমন products/ab12cd.jpg — file নিজে storage-এ।
    #[default]
    pub image_path: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
}

// Class 17: ProductPolicy — product বদলানোর অনুমতি শুধু admin-এর।
// Policy মানে কাজ অনুযায়ী নিয়মের খাতা; false ফেরত মানে 403।
pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn create(user: &User) -> bool {
        user.is_admin()
    }

    pub fn update(user: &User, _product: &Product) -> bool {
        user.is_admin()
    }

    pub fn delete(user: &User, _product: &Product) -> bool {
        user.is_admin()
    }
}
