use laravel::db;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Category, Product};

// Class 15: query builder দিয়ে হিসাব — filter, order, aggregate।
pub async fn products_summary() -> laravel::Result<Json<serde_json::Value>> {
    let affordable = Product::query()
        .filter(Product::price.between(500, 2000))
        .order_by(Product::price)
        .get()
        .await?;
    let total_products = Product::query().count().await?;
    let price_sum: Option<i64> = Product::query().sum(Product::price).await?;
    let price_avg: Option<f64> = Product::query().avg(Product::price).await?;
    let stock_sum: Option<i64> = Product::query().sum(Product::stock).await?;
    let price_max: Option<i64> = Product::query().max(Product::price).await?;
    let price_min: Option<i64> = Product::query().min(Product::price).await?;

    Ok(Json(serde_json::json!({
        "total_products": total_products,
        "affordable_count": affordable.len(),
        "affordable": affordable.iter().map(|p| serde_json::json!({
            "name": p.name, "price": p.price, "stock": p.stock,
        })).collect::<Vec<_>>(),
        "price_sum": price_sum,
        "price_avg": price_avg,
        "stock_sum": stock_sum,
        "price_max": price_max,
        "price_min": price_min,
        "demo": true,
    })))
}

async fn counts() -> laravel::Result<(u64, u64)> {
    Ok((
        Product::query().count().await?,
        Category::query().count().await?,
    ))
}

// Class 15: transaction সফল — category ও product একসঙ্গে save হয়।
pub async fn transaction_success() -> laravel::Result<Json<serde_json::Value>> {
    let (products_before, categories_before) = counts().await?;

    let (category_id, product_id) = db::transaction(async |_tx| {
        let category = create!(Category {
            name: "Gift Sets".to_string(),
        })
        .await?;
        let product = create!(Product {
            name: "Gift Box (Demo)".to_string(),
            price: 1290,
            stock: 25,
            category_id: Some(category.id),
        })
        .await?;
        Ok((category.id, product.id))
    })
    .await?;

    let (products_after, categories_after) = counts().await?;
    Ok(Json(serde_json::json!({
        "message": "Transaction committed",
        "category_id": category_id,
        "product_id": product_id,
        "products_before": products_before,
        "categories_before": categories_before,
        "products_after": products_after,
        "categories_after": categories_after,
        "demo": true,
    })))
}

// Class 15: transaction ব্যর্থ — মাঝপথে error, সব rollback।
pub async fn transaction_rollback() -> laravel::Result<Json<serde_json::Value>> {
    let (products_before, categories_before) = counts().await?;

    let result: laravel::Result<()> = db::transaction(async |_tx| {
        let category = create!(Category {
            name: "Rollback Test".to_string(),
        })
        .await?;
        create!(Product {
            name: "Rollback Product (Demo)".to_string(),
            price: 999,
            stock: 10,
            category_id: Some(category.id),
        })
        .await?;
        // ধরুন এই ধাপে payment ব্যর্থ হলো — ইচ্ছে করে error।
        Err(laravel::Error::msg("simulated payment failure (demo)"))
    })
    .await;

    let (products_after, categories_after) = counts().await?;
    Ok(Json(serde_json::json!({
        "message": "Transaction rolled back",
        "error": result.err().map(|e| e.to_string()),
        "products_before": products_before,
        "categories_before": categories_before,
        "products_after": products_after,
        "categories_after": categories_after,
        "demo": true,
    })))
}
