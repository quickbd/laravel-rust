use laravel::cache;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::Category;

// Class 14: category তৈরি, তালিকা (product সংখ্যাসহ), এক category-র সব product।
// Class 20: নাম unique — একই নামে দুটি category হবে না।
#[laravel::input(fills = Category)]
#[validate(anyone)]
pub struct StoreCategory {
    #[validate(required, min_length(3), max_length(255), unique(Category::name))]
    pub name: String,
}


// Class 30: category তালিকা (product সংখ্যাসহ) cache-এ — cache মানে কাছের কপি।
// Shop/home/API প্রতিবার একই query না চালিয়ে 10 মিনিটের কপি পড়ে।
// Admin category বা product বদলালেই forget করে কপি ফেলে দেওয়া হয়,
// নইলে ক্রেতা পুরনো নাম/সংখ্যা দেখবে (stale cache)।
pub const CATEGORIES_CACHE_KEY: &str = "shop:categories";

pub async fn cached_category_rows() -> laravel::Result<Vec<serde_json::Value>> {
    cache::remember(CATEGORIES_CACHE_KEY, 10.minutes(), async || {
        let categories = Category::query()
            .with_count(Category::products)
            .order_by(Category::id)
            .get()
            .await?;
        Ok(categories
            .iter()
            .map(|category| {
                serde_json::json!({
                    "id": category.id,
                    "name": category.name,
                    "products_count": category.products.count(),
                })
            })
            .collect())
    })
    .await
}

pub async fn forget_category_cache() -> laravel::Result<()> {
    cache::forget(CATEGORIES_CACHE_KEY).await?;
    Ok(())
}

// Class 20: admin category page — তালিকা, তৈরি, নাম বদল, মোছা।
// Route-এ Authenticate + ensure_admin পাহারা আছে (Class 17)।
pub async fn admin_index() -> laravel::Result<Page> {
    let categories = Category::query()
        .with_count(Category::products)
        .order_by(Category::id)
        .get()
        .await?;
    let rows: Vec<serde_json::Value> = categories
        .iter()
        .map(|category| {
            serde_json::json!({
                "id": category.id,
                "name": category.name,
                "products_count": category.products.count(),
            })
        })
        .collect();
    Ok(inertia::render(
        "AdminCategories",
        props! { shopName => "DemoShop", categories => rows },
    ))
}

pub async fn store_web(Valid(form): Valid<StoreCategory>) -> laravel::Result<Redirect> {
    let category = create!(Category { ..&form }).await?;
    forget_category_cache().await?;
    inertia::flash("toast", format!("Category {} created", category.name))?;
    Ok(Redirect::to("/admin/categories"))
}

#[laravel::input(fills = Category)]
#[validate(anyone)]
pub struct UpdateCategory {
    #[validate(required, min_length(3), max_length(255))]
    pub name: String,
}

pub async fn update_web(
    mut category: Category,
    Valid(form): Valid<UpdateCategory>,
) -> laravel::Result<Redirect> {
    // অন্য category-র একই নাম থাকলে বদলানো যাবে না (unique-এর হাতে-করা যাচাই,
    // কারণ নিজের বর্তমান নামটাই আবার পাঠালে সেটা ভুল নয়)।
    let duplicate = Category::query()
        .filter(Category::name.eq(&form.name))
        .first()
        .await?;
    if let Some(other) = duplicate {
        if other.id != category.id {
            inertia::flash(
                "toast",
                format!("{} name already exists, rename cancelled", form.name),
            )?;
            return Ok(Redirect::to("/admin/categories"));
        }
    }
    laravel::model::update!(category { ..&form }).await?;
    forget_category_cache().await?;
    inertia::flash("toast", format!("Category renamed to {}", category.name))?;
    Ok(Redirect::to("/admin/categories"))
}

pub async fn destroy_web(mut category: Category) -> laravel::Result<Redirect> {
    // Product থাকা category মোছা যাবে না — আগে product অন্য category-তে
    // সরাতে হবে। এতে কোনো product হঠাৎ category-ছাড়া হয়ে যায় না।
    category.load(Category::products).await?;
    if !category.products.is_empty() {
        inertia::flash(
            "toast",
            format!(
                "{} has {} products, move them first, delete cancelled",
                category.name,
                category.products.len()
            ),
        )?;
        return Ok(Redirect::to("/admin/categories"));
    }
    let name = category.name.clone();
    category.delete().await?;
    forget_category_cache().await?;
    inertia::flash("toast", format!("Category {name} deleted"))?;
    Ok(Redirect::to("/admin/categories"))
}

pub async fn store_api(
    Valid(form): Valid<StoreCategory>,
) -> laravel::Result<laravel::http::Created<serde_json::Value>> {
    let category = create!(Category { ..&form }).await?;
    forget_category_cache().await?;
    Ok(laravel::http::Created(serde_json::json!({
        "message": "Category saved to the database",
        "id": category.id,
        "name": category.name,
        "demo": true,
    })))
}

// with_count: product না এনে শুধু সংখ্যাটা আনা।
pub async fn index_api() -> laravel::Result<Json<serde_json::Value>> {
    let rows = cached_category_rows().await?;
    Ok(Json(serde_json::json!({
        "count": rows.len(),
        "categories": rows,
        "demo": true,
    })))
}

// has_many eager loading: category-র সঙ্গে তার সব product একসঙ্গে আনা।
pub async fn show_api(category: Category) -> laravel::Result<Json<serde_json::Value>> {
    let mut category = category;
    category.load(Category::products).await?;
    Ok(Json(serde_json::json!({
        "id": category.id,
        "name": category.name,
        "products_count": category.products.len(),
        "products": &*category.products,
        "demo": true,
    })))
}

// সাবধানতা পরীক্ষা: category মুছলে product-এর কী হয় (null_on_delete)।
pub async fn destroy_api(category: Category) -> laravel::Result<Json<serde_json::Value>> {
    let (id, name) = (category.id, category.name.clone());
    category.delete().await?;
    forget_category_cache().await?;
    Ok(Json(serde_json::json!({
        "message": "Category deleted",
        "id": id,
        "name": name,
        "demo": true,
    })))
}
