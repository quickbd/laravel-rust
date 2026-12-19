use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::cart::cart_items;
use crate::models::{Coupon, Order, OrderItem, Product, User};

// Class 25: checkout — coupon, Cash on Delivery order, stock কমানো।
// হিসাব সবসময় server-এ, integer টাকায়। Delivery charge 60 টাকা;
// ছাড়ের পর 5000 টাকা বা বেশি হলে delivery ফ্রি।
const DELIVERY_CHARGE: i64 = 60;
const FREE_DELIVERY_MIN: i64 = 5000;

// Class 32: হিসাবের খাঁটি (pure) অংশ আলাদা function-এ — একই input-এ
// সবসময় একই output, database লাগে না, তাই unit test দিয়ে সরাসরি
// যাচাই করা যায় (tests/shop_math.rs)।
pub fn delivery_and_total(subtotal: i64, discount: i64) -> (i64, i64) {
    let payable = subtotal - discount;
    let delivery = if payable >= FREE_DELIVERY_MIN {
        0
    } else {
        DELIVERY_CHARGE
    };
    (delivery, payable + delivery)
}

// Class 32: ছাড়ের অঙ্কের খাঁটি হিসাব — percent হলে শতকরা, fixed হলে
// নির্দিষ্ট টাকা; max_discount সীমা থাকলে তার বেশি নয়, subtotal-এর
// বেশিও নয়। Database ছাড়াই unit test করা যায়।
pub fn discount_amount(
    discount_type: &str,
    discount_value: i64,
    max_discount: Option<i64>,
    subtotal: i64,
) -> i64 {
    let mut discount = if discount_type == "percent" {
        subtotal * discount_value / 100
    } else {
        discount_value
    };
    if let Some(max_discount) = max_discount {
        discount = discount.min(max_discount);
    }
    discount.min(subtotal)
}

// Coupon-এর ছাড় server হিসাব করে: code আছে কিনা, চালু কিনা,
// মেয়াদ আছে কিনা, সর্বনিম্ন কেনাকাটা হয়েছে কিনা — সব যাচাই এখানে।
async fn coupon_discount(
    code: &str,
    subtotal: i64,
) -> laravel::Result<Result<(i64, String), String>> {
    let code = code.trim().to_uppercase();
    if code.is_empty() {
        return Ok(Ok((0, String::new())));
    }
    let coupon = Coupon::query()
        .filter(Coupon::code.eq(&code))
        .first()
        .await?;
    let Some(coupon) = coupon else {
        return Ok(Err(format!("{code} coupon পাওয়া যায়নি")));
    };
    if !coupon.is_active {
        return Ok(Err(format!("{code} coupon এখন বন্ধ আছে")));
    }
    if let Some(expires_at) = coupon.expires_at {
        if expires_at < laravel::now().timestamp() {
            return Ok(Err(format!("{code} coupon-এর মেয়াদ শেষ")));
        }
    }
    if subtotal < coupon.min_subtotal {
        return Ok(Err(format!(
            "{code} coupon-এর জন্য কমপক্ষে {} টাকার কেনাকাটা লাগবে",
            coupon.min_subtotal
        )));
    }
    let discount = discount_amount(
        &coupon.discount_type,
        coupon.discount_value,
        coupon.max_discount,
        subtotal,
    );
    Ok(Ok((discount, code)))
}

// Cart-এর লাইন database থেকে তাজা দামে পড়া (Class 24-এর একই নিয়ম)।
async fn cart_lines(session: &Session) -> laravel::Result<Vec<(Product, i64)>> {
    let mut lines = Vec::new();
    for item in cart_items(session) {
        if let Some(product) = Product::query()
            .filter(Product::id.eq(item.product_id))
            .first()
            .await?
        {
            lines.push((product, item.quantity));
        }
    }
    Ok(lines)
}

#[laravel::query]
pub struct CheckoutQuery {
    #[default]
    pub coupon: String,
}

// Checkout page: login লাগবে (order কার, তা জানতে হবে)।
// Guest এলে login page-এ যাবে, cart session-এ থেকে যাবে।
pub async fn index(
    session: Session,
    user: Authenticated<User>,
    Query(query): Query<CheckoutQuery>,
) -> laravel::Result<Response> {
    let lines = cart_lines(&session).await?;
    if lines.is_empty() {
        inertia::flash("toast", "Cart খালি, আগে product যোগ করুন".to_string())?;
        return Ok(Redirect::to("/cart").into_response());
    }
    let subtotal: i64 = lines.iter().map(|(p, q)| p.price * q).sum();
    let (discount, coupon_code, coupon_error) = match coupon_discount(&query.coupon, subtotal).await?
    {
        Ok((discount, code)) => (discount, code, String::new()),
        Err(message) => (0, query.coupon.trim().to_uppercase(), message),
    };
    let (delivery, total) = delivery_and_total(subtotal, discount);
    let rows: Vec<serde_json::Value> = lines
        .iter()
        .map(|(product, quantity)| {
            serde_json::json!({
                "product_id": product.id,
                "name": product.name,
                "price": product.price,
                "stock": product.stock,
                "quantity": quantity,
                "line_total": product.price * quantity,
            })
        })
        .collect();
    Ok(inertia::render(
        "Checkout",
        props! {
            shopName => "DemoShop",
            customerName => user.name.clone(),
            items => rows,
            subtotal => subtotal,
            discount => discount,
            deliveryCharge => delivery,
            total => total,
            couponCode => coupon_code,
            couponError => coupon_error,
        },
    )
    .into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct PlaceOrder {
    #[validate(required, min_length(3), max_length(255))]
    pub customer_name: String,
    // বাংলাদেশি মোবাইল নম্বর: 01 দিয়ে শুরু, তারপর 3-9, মোট 11 অঙ্ক।
    #[validate(required, regex(r"\A01[3-9][0-9]{8}\z"))]
    pub phone: String,
    #[validate(required, min_length(10), max_length(500))]
    pub address: String,
    // Option মানে খালি পাঠানো যাবে — coupon না থাকলেও order চলবে।
    #[validate(max_length(50))]
    pub coupon_code: Option<String>,
}

// Order দেওয়া: এক transaction-এ order + order_items + stock কমানো।
// Stock যথেষ্ট না থাকলে পুরোটা rollback — অর্ধেক order থাকবে না,
// cart-ও খালি হবে না। Cart খালি হয় শুধু সফল order-এর পর।
pub async fn store(
    session: Session,
    user: Authenticated<User>,
    Valid(form): Valid<PlaceOrder>,
) -> laravel::Result<Redirect> {
    let items = cart_items(&session);
    if items.is_empty() {
        inertia::flash("toast", "Cart খালি, order দেওয়া যায়নি".to_string())?;
        return Ok(Redirect::to("/cart"));
    }
    let user_id = user.id as i64;
    let result: laravel::Result<Order> = db::transaction(async |_tx| {
        // Transaction-এর ভেতরে আবার database থেকে দাম ও stock পড়া —
        // cart-এ যোগ করার পর দাম বদলে থাকলে নতুন দামই ধরবে।
        let mut lines: Vec<(Product, i64)> = Vec::new();
        for item in &items {
            let product = Product::query()
                .filter(Product::id.eq(item.product_id))
                .first()
                .await?;
            let Some(product) = product else {
                return Err(laravel::Error::msg(
                    "cart-এর একটা product আর দোকানে নেই, cart দেখে আবার চেষ্টা করুন",
                ));
            };
            if item.quantity > product.stock {
                return Err(laravel::Error::msg(format!(
                    "{}-এর stock মাত্র {}, আপনি চেয়েছেন {}টি — quantity কমিয়ে আবার চেষ্টা করুন",
                    product.name, product.stock, item.quantity
                )));
            }
            lines.push((product, item.quantity));
        }
        let subtotal: i64 = lines.iter().map(|(p, q)| p.price * q).sum();
        let (discount, coupon_code) = match coupon_discount(form.coupon_code.as_deref().unwrap_or(""), subtotal).await? {
            Ok(pair) => pair,
            Err(message) => return Err(laravel::Error::msg(message)),
        };
        let (delivery, total) = delivery_and_total(subtotal, discount);
        let order = create!(Order {
            user_id,
            customer_name: &form.customer_name,
            phone: &form.phone,
            address: &form.address,
            subtotal,
            discount,
            delivery_charge: delivery,
            total,
            coupon_code: if coupon_code.is_empty() {
                None
            } else {
                Some(coupon_code)
            },
            status: "pending".to_string(),
        })
        .await?;
        for (mut product, quantity) in lines {
            // Snapshot: order-এর সময়ের নাম ও দাম কপি করে রাখা।
            create!(OrderItem {
                order_id: order.id,
                product_id: Some(product.id),
                product_name: product.name.clone(),
                price: product.price,
                quantity,
            })
            .await?;
            laravel::model::update!(product { stock: product.stock - quantity }).await?;
        }
        Ok(order)
    })
    .await;
    match result {
        Ok(order) => {
            session.forget("cart");
            // Class 29: order commit হওয়ার পর confirmation job queue-তে।
            // Email/notification ধীর কাজ — ক্রেতাকে অপেক্ষা করানো নয়।
            // Dispatch ব্যর্থ হলেও order হয়ে গেছে, তাই request ব্যর্থ নয়।
            if let Err(error) = (crate::jobs::SendOrderConfirmation { order_id: order.id })
                .dispatch()
                .await
            {
                tracing::error!(%error, order_id = order.id, "confirmation job dispatch failed");
            }
            inertia::flash(
                "toast",
                format!("Order {} দেওয়া হয়েছে, মোট {} টাকা (COD)", order.id, order.total),
            )?;
            Ok(Redirect::to(&format!("/checkout/success/{}", order.id)))
        }
        Err(error) => {
            inertia::flash("toast", error.to_string())?;
            Ok(Redirect::to("/checkout"))
        }
    }
}

// Order সফল page: শুধু নিজের order — অন্যের order id বসালে 404।
pub async fn success(
    user: Authenticated<User>,
    mut order: Order,
) -> laravel::Result<Page> {
    laravel::abort_if(order.user_id != user.id as i64, 404)?;
    order.load(Order::items).await?;
    let items: Vec<serde_json::Value> = order
        .items
        .iter()
        .map(|item| {
            serde_json::json!({
                "product_name": item.product_name,
                "price": item.price,
                "quantity": item.quantity,
                "line_total": item.price * item.quantity,
            })
        })
        .collect();
    Ok(inertia::render(
        "OrderSuccess",
        props! {
            shopName => "DemoShop",
            order => serde_json::json!({
                "id": order.id,
                "customer_name": order.customer_name,
                "phone": order.phone,
                "address": order.address,
                "subtotal": order.subtotal,
                "discount": order.discount,
                "delivery_charge": order.delivery_charge,
                "total": order.total,
                "coupon_code": order.coupon_code,
                "status": order.status,
            }),
            items => items,
        },
    ))
}
