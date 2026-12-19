// Class 08: handler, request/response, JSON, status code, header.
// Class 12 থেকে product database থেকে আসে (demo data rows)।
use laravel::http::Created;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::Product;
use serde_json::{Value, json};

// Class 20: home page — category তালিকা (সংখ্যাসহ) আর সর্বশেষ product।
// সব তথ্য database থেকে; দাম integer টাকায়, data নমুনা (Demo)।
pub async fn home() -> laravel::Result<Page> {
    // Class 30: category তালিকা cache থেকে (10 মিনিটের কপি)।
    let category_rows = crate::http::handlers::categories::cached_category_rows().await?;
    // সর্বশেষ 8টি product (বড় id আগে), category-সহ একসঙ্গে আনা।
    let latest = Product::query()
        .with(Product::category)
        .order_by(Product::id.desc())
        .limit(8)
        .get()
        .await?;
    Ok(inertia::render(
        "Home",
        props! {
            shopName => "DemoShop",
            categories => category_rows,
            latestProducts => latest,
        },
    ))
}


// JSON response: a Serialize struct wrapped in Json.
// Found -> 200 with the product; missing -> 404 with a JSON message.
// Class 12: route model binding — না পেলে Laravel নিজে 404 পাঠায়।
pub async fn product_json(product: Product) -> Json<Product> {
    Json(product)
}

// Query string input: /api/search?q=shoe
#[laravel::query]
pub struct SearchQuery {
    #[default]
    pub q: String,
}

pub async fn search(Query(query): Query<SearchQuery>) -> laravel::Result<Json<Value>> {
    let needle = query.q.to_lowercase();
    let found: Vec<Product> = Product::all()
        .await?
        .into_iter()
        .filter(|p| needle.is_empty() || p.name.to_lowercase().contains(&needle))
        .collect();
    Ok(Json(json!({
        "query": query.q,
        "count": found.len(),
        "products": found,
        "demo": true,
    })))
}

// JSON body input: POST /api/cart/add  {"product_id": 1, "quantity": 2}
// Returns 201 Created. Parsing only today; validation rules in Class 10.
#[laravel::input]
pub struct CartInput {
    pub product_id: u64,
    pub quantity: u64,
}

pub async fn cart_add(request: Request) -> laravel::Result<Created<Value>> {
    let input: CartInput = request.parse()?;
    Ok(Created(json!({
        "message": "Added to cart (demo)",
        "product_id": input.product_id,
        "quantity": input.quantity,
        "demo": true,
    })))
}

// Class 22: customer shop page — খোঁজা, category, দামের range, sort, pagination।
// Guest-ও দেখতে পারে; দাম integer টাকায়, সব data নমুনা (Demo)।
#[laravel::query]
pub struct ShopQuery {
    #[default]
    pub q: String,
    pub category_id: Option<i64>,
    pub min_price: Option<i64>,
    pub max_price: Option<i64>,
    #[default]
    pub sort: String,
}

// Stock অবস্থা server-এই হিসাব (Class 21-এর একই নিয়ম):
// 0 হলে out, 1 থেকে 5 low, বেশি হলে ok। Stock শেষ product লুকানো হয় না।
fn stock_status(stock: i64) -> &'static str {
    if stock <= 0 {
        "out"
    } else if stock <= 5 {
        "low"
    } else {
        "ok"
    }
}

pub async fn shop(Query(query): Query<ShopQuery>) -> laravel::Result<Page> {
    // দামের সীমা পরিষ্কার করা: negative হলে 0, min বড় হলে দুটো বদলে নেওয়া,
    // যাতে ভুল করে উল্টো range দিলেও খালি ফল না আসে।
    let mut min_price = query.min_price.map(|v| v.max(0));
    let mut max_price = query.max_price.map(|v| v.max(0));
    if let (Some(min), Some(max)) = (min_price, max_price) {
        if min > max {
            min_price = Some(max);
            max_price = Some(min);
        }
    }
    let base = Product::query()
        .with(Product::category)
        .filter(Product::name.contains(&query.q))
        .when_some(query.category_id, |q, category_id| {
            q.filter(Product::category_id.eq(category_id))
        })
        .when_some(min_price, |q, min| q.filter(Product::price.ge(min)))
        .when_some(max_price, |q, max| q.filter(Product::price.le(max)));
    // Sort: অজানা মান এলে newest (বড় id আগে) — ভুল sort-এ page ভাঙে না।
    let page = match query.sort.as_str() {
        "price_asc" => base.order_by(Product::price).paginate(8).await?,
        "price_desc" => base.order_by(Product::price.desc()).paginate(8).await?,
        "name" => base.order_by(Product::name).paginate(8).await?,
        _ => base.order_by(Product::id.desc()).paginate(8).await?,
    };
    let rows: Vec<Value> = page
        .items()
        .iter()
        .map(|product| {
            json!({
                "id": product.id,
                "name": product.name,
                "price": product.price,
                "stock": product.stock,
                "stock_status": stock_status(product.stock),
                "image_path": product.image_path,
                "category": product.category.as_ref().map(|c| c.name.clone()),
            })
        })
        .collect();
    // Sidebar-এর জন্য category তালিকা সংখ্যাসহ।
    // Class 30: category তালিকা cache থেকে (10 মিনিটের কপি)।
    let category_rows = crate::http::handlers::categories::cached_category_rows().await?;
    Ok(inertia::render(
        "Shop",
        props! {
            shopName => "DemoShop",
            products => rows,
            categories => category_rows,
            filters => json!({
                "q": query.q,
                "category_id": query.category_id,
                "min_price": min_price,
                "max_price": max_price,
                "sort": query.sort,
            }),
            pagination => json!({
                "total": page.total(),
                "per_page": page.per_page(),
                "current_page": page.current_page(),
                "last_page": page.last_page(),
            }),
        },
    ))
}
