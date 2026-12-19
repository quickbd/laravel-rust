use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::guards::{current_token, hash_token};
use crate::models::{ApiToken, Category, Order, Product, User};

// Class 28: versioned REST API — সব ঠিকানা /api/v1 দিয়ে শুরু।
// উত্তরের আকার একই রকম: data, আর তালিকায় meta pagination।
// পড়া সবার জন্য খোলা; নিজের তথ্য token দিয়ে; লেখা শুধু admin token-এ।

fn product_row(product: &Product) -> serde_json::Value {
    serde_json::json!({
        "id": product.id,
        "name": product.name,
        "price": product.price,
        "stock": product.stock,
        "image_path": product.image_path,
        "category": product.category.as_ref().map(|c| c.name.clone()),
    })
}

#[laravel::query]
pub struct ProductQuery {
    #[default]
    pub q: String,
    pub category_id: Option<i64>,
    pub per_page: Option<u64>,
}

// GET /api/v1/products — খোঁজা, category ছাঁকা, pagination meta-সহ।
pub async fn products(Query(query): Query<ProductQuery>) -> laravel::Result<Json<serde_json::Value>> {
    let per_page = query.per_page.unwrap_or(8).clamp(1, 50);
    let page = Product::query()
        .with(Product::category)
        .filter(Product::name.contains(&query.q))
        .when_some(query.category_id, |q, category_id| {
            q.filter(Product::category_id.eq(category_id))
        })
        .order_by(Product::id.desc())
        .paginate(per_page)
        .await?;
    Ok(Json(serde_json::json!({
        "data": page.items().iter().map(product_row).collect::<Vec<_>>(),
        "meta": {
            "total": page.total(),
            "per_page": page.per_page(),
            "current_page": page.current_page(),
            "last_page": page.last_page(),
        },
    })))
}

// GET /api/v1/products/{product} — একটা product, না পেলে 404।
pub async fn product(mut product: Product) -> laravel::Result<Json<serde_json::Value>> {
    product.load(Product::category).await?;
    Ok(Json(serde_json::json!({ "data": product_row(&product) })))
}

// GET /api/v1/categories — category তালিকা, product সংখ্যাসহ।
pub async fn categories() -> laravel::Result<Json<serde_json::Value>> {
    // Class 30: একই cached তালিকা shop page-এর সঙ্গে ভাগ করা।
    let rows = crate::http::handlers::categories::cached_category_rows().await?;
    Ok(Json(serde_json::json!({ "data": rows })))
}

#[laravel::input]
#[validate(anyone)]
pub struct ApiLogin {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[validate(max_length(100))]
    pub device_name: Option<String>,
}

// POST /api/v1/login — email ও password মিললে নতুন token একবার দেখানো হয়।
// Database-এ থাকে শুধু hash; abilities role অনুযায়ী, customer read,
// admin read ও admin। ভুল তথ্যে 422, কোনটা ভুল বলা হয় না।
pub async fn login(
    input: laravel::validation::ValidRequest<ApiLogin>,
) -> laravel::Result<laravel::http::Created<serde_json::Value>> {
    // Class 30: rate limit — একই email ও IP থেকে মিনিটে 5টা ব্যর্থ চেষ্টা।
    // সফল login গোনা হয় না; সীমা পার হলে 429 আর Retry-After header।
    let (form, request) = input.into_parts();
    let limit = laravel::rate_limit::Limit::per_minute(5);
    let key = format!("api-login:{}|{}", form.email, request.ip());
    laravel::rate_limit::check(&key, limit).await??;
    let user = User::query()
        .filter(User::email.eq(&form.email))
        .first()
        .await?;
    let Some(user) = user else {
        laravel::rate_limit::hit(&key, limit).await?;
        invalid!(email => "These credentials do not match our records.");
    };
    if !laravel::hash::check(&form.password, &user.password).await {
        laravel::rate_limit::hit(&key, limit).await?;
        invalid!(email => "These credentials do not match our records.");
    }
    laravel::rate_limit::clear(&key).await?;
    let plain = laravel::str::random(40);
    let abilities = if user.is_admin() { "read,admin" } else { "read" };
    create!(ApiToken {
        user_id: user.id as i64,
        name: form.device_name.clone().unwrap_or_else(|| "api".to_string()),
        token_hash: hash_token(&plain),
        abilities: abilities.to_string(),
    })
    .await?;
    Ok(laravel::http::Created(serde_json::json!({
        "data": {
            "token": plain,
            "token_type": "Bearer",
            "abilities": abilities.split(',').collect::<Vec<_>>(),
            "user": { "id": user.id, "name": user.name, "email": user.email, "role": user.role },
        }
    })))
}

// GET /api/v1/me — token দিয়ে নিজের পরিচয়, password hash কখনো নয়।
pub async fn me(user: Authenticated<User>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "data": { "id": user.id, "name": user.name, "email": user.email, "role": user.role }
    }))
}

// GET /api/v1/my-orders — শুধু নিজের order, সর্বশেষ আগে।
pub async fn my_orders(user: Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    let orders = Order::query()
        .with_count(Order::items)
        .filter(Order::user_id.eq(user.id as i64))
        .order_by(Order::id.desc())
        .paginate(5)
        .await?;
    let rows: Vec<serde_json::Value> = orders
        .items()
        .iter()
        .map(|order| {
            serde_json::json!({
                "id": order.id,
                "status": order.status,
                "total": order.total,
                "items_count": order.items.count(),
            })
        })
        .collect();
    Ok(Json(serde_json::json!({
        "data": rows,
        "meta": { "total": orders.total(), "current_page": orders.current_page(),
                  "last_page": orders.last_page() },
    })))
}

// POST /api/v1/logout — এই token-টাই বাতিল, এরপর একই token-এ 401।
pub async fn logout(request: Request) -> laravel::Result<Json<serde_json::Value>> {
    if let Some(token) = current_token(&request).await? {
        token.delete().await?;
    }
    Ok(Json(serde_json::json!({ "data": { "message": "Token revoked" } })))
}

#[laravel::input(fills = Product)]
#[validate(authenticated)]
pub struct StoreProductApi {
    #[validate(required, min_length(3), max_length(255))]
    pub name: String,
    #[validate(required, min_value(1), max_value(1000000))]
    pub price: i64,
    #[validate(required, min_value(0), max_value(10000))]
    pub stock: i64,
    #[validate(required, exists(Category::id))]
    pub category_id: Option<i64>,
}

// POST /api/v1/products — শুধু admin token, সফল হলে 201।
pub async fn store_product(
    Valid(form): Valid<StoreProductApi>,
) -> laravel::Result<laravel::http::Created<serde_json::Value>> {
    let mut product = create!(Product { ..&form }).await?;
    crate::http::handlers::categories::forget_category_cache().await?;
    product.load(Product::category).await?;
    Ok(laravel::http::Created(
        serde_json::json!({ "data": product_row(&product) }),
    ))
}

// PATCH /api/v1/products/{product} — শুধু admin token।
pub async fn update_product(
    mut product: Product,
    Valid(form): Valid<StoreProductApi>,
) -> laravel::Result<Json<serde_json::Value>> {
    laravel::model::update!(product { ..&form }).await?;
    crate::http::handlers::categories::forget_category_cache().await?;
    product.load(Product::category).await?;
    Ok(Json(serde_json::json!({ "data": product_row(&product) })))
}

// DELETE /api/v1/products/{product} — শুধু admin token, ছবির file-সহ মোছা।
pub async fn destroy_product(
    product: Product,
) -> laravel::Result<Json<serde_json::Value>> {
    let (id, name) = (product.id, product.name.clone());
    if let Some(path) = &product.image_path {
        laravel::storage::disk("public")?.delete(path).await?;
    }
    product.delete().await?;
    crate::http::handlers::categories::forget_category_cache().await?;
    Ok(Json(serde_json::json!({
        "data": { "message": "Product deleted", "id": id, "name": name }
    })))
}
