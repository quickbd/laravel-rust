use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::Product;

// Class 24: session cart — session-এ শুধু product id আর quantity থাকে,
// দাম কখনো session-এ নয়। Cart page প্রতিবার database থেকে আসল
// নাম, দাম, ছবি, stock পড়ে হিসাব করে, তাই দাম বদলালে cart-ও বদলায়,
// আর ক্রেতা নিজে দাম বানিয়ে পাঠাতে পারে না।
#[derive(Clone, Serialize, Deserialize)]
pub struct CartItem {
    pub product_id: i64,
    pub quantity: i64,
}

pub fn cart_items(session: &Session) -> Vec<CartItem> {
    session.get("cart").unwrap_or_default()
}

fn save_cart(session: &Session, items: &[CartItem]) {
    session.put("cart", items.to_vec());
}

// Navigation-এর cart সংখ্যা: মোট quantity (shared prop-এ যায়)।
pub fn cart_count(session: &Session) -> i64 {
    cart_items(session).iter().map(|item| item.quantity).sum()
}

#[laravel::input]
#[validate(anyone)]
pub struct AddToCart {
    #[validate(required, min_value(1), max_value(100))]
    pub quantity: i64,
}

// Details page থেকে cart-এ যোগ: stock শেষ হলে যোগ হয় না,
// quantity stock-এর বেশি হলে stock পর্যন্তই আটকে যায় (clamp)।
pub async fn add(
    session: Session,
    product: Product,
    Valid(form): Valid<AddToCart>,
) -> laravel::Result<Redirect> {
    if product.stock <= 0 {
        inertia::flash(
            "toast",
            format!("{} stock শেষ, cart-এ যোগ করা যায়নি", product.name),
        )?;
        return Ok(Redirect::to(&format!("/products/{}", product.id)));
    }
    let mut items = cart_items(&session);
    if let Some(item) = items.iter_mut().find(|i| i.product_id == product.id) {
        item.quantity = (item.quantity + form.quantity).min(product.stock);
    } else {
        items.push(CartItem {
            product_id: product.id,
            quantity: form.quantity.min(product.stock),
        });
    }
    save_cart(&session, &items);
    inertia::flash("toast", format!("{} cart-এ যোগ হয়েছে", product.name))?;
    Ok(Redirect::to("/cart"))
}

// Cart page: session-এর id ধরে database থেকে তাজা তথ্য,
// subtotal server-এ integer টাকায়। মুছে যাওয়া product থাকলে
// সেটা বাদ দিয়ে জানিয়ে দেওয়া হয়, page ভাঙে না।
pub async fn index(session: Session) -> laravel::Result<Page> {
    let items = cart_items(&session);
    let mut rows = Vec::new();
    let mut subtotal: i64 = 0;
    let mut removed = 0;
    for item in &items {
        let product = Product::query()
            .filter(Product::id.eq(item.product_id))
            .first()
            .await?;
        match product {
            Some(product) => {
                let quantity = item.quantity.clamp(1, product.stock.max(1));
                let line_total = product.price * quantity;
                subtotal += line_total;
                rows.push(serde_json::json!({
                    "product_id": product.id,
                    "name": product.name,
                    "price": product.price,
                    "stock": product.stock,
                    "image_path": product.image_path,
                    "quantity": quantity,
                    "line_total": line_total,
                }));
            }
            None => removed += 1,
        }
    }
    if removed > 0 {
        let kept: Vec<CartItem> = items
            .iter()
            .filter(|i| rows.iter().any(|r| r["product_id"] == i.product_id))
            .cloned()
            .collect();
        save_cart(&session, &kept);
    }
    Ok(inertia::render(
        "Cart",
        props! {
            shopName => "DemoShop",
            items => rows,
            subtotal => subtotal,
            removedCount => removed,
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateCartItem {
    #[validate(required, min_value(1), max_value(100))]
    pub quantity: i64,
}

// Quantity বদল: 1-এর নিচে নয়, stock-এর বেশি নয় (server-এ clamp)।
pub async fn update(
    session: Session,
    product: Product,
    Valid(form): Valid<UpdateCartItem>,
) -> laravel::Result<Redirect> {
    let mut items = cart_items(&session);
    if let Some(item) = items.iter_mut().find(|i| i.product_id == product.id) {
        item.quantity = form.quantity.clamp(1, product.stock.max(1));
        save_cart(&session, &items);
    }
    Ok(Redirect::to("/cart"))
}

// একটা item মোছা: শুধু সেই id-টা session থেকে বাদ।
pub async fn remove(session: Session, product: Product) -> laravel::Result<Redirect> {
    let items: Vec<CartItem> = cart_items(&session)
        .into_iter()
        .filter(|i| i.product_id != product.id)
        .collect();
    save_cart(&session, &items);
    inertia::flash("toast", format!("{} cart থেকে মোছা হয়েছে", product.name))?;
    Ok(Redirect::to("/cart"))
}

// পুরো cart খালি: session থেকে cart key-টাই মুছে ফেলা (forget)।
pub async fn clear(session: Session) -> laravel::Result<Redirect> {
    session.forget("cart");
    inertia::flash("toast", "Cart খালি করা হয়েছে".to_string())?;
    Ok(Redirect::to("/cart"))
}
