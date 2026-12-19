use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::{Order, User};

// Class 26: customer-এর নিজের order history।
// মূল নিয়ম ownership: query-তেই user_id শর্ত, তাই অন্যের order
// তালিকাতেই আসে না; detail-এ অন্যের id বসালে 404 (আছে কিনা জানানো নয়)।
// Status বদলান admin (Class 27) — customer শুধু দেখে।

pub fn status_label(status: &str) -> &'static str {
    match status {
        "pending" => "অপেক্ষায়",
        "confirmed" => "নিশ্চিত হয়েছে",
        "shipped" => "পাঠানো হয়েছে",
        "delivered" => "পৌঁছেছে",
        "cancelled" => "বাতিল",
        _ => "অজানা",
    }
}

// Timeline-এর ধাপ: pending 0, confirmed 1, shipped 2, delivered 3।
// Cancelled আলাদা — যাত্রা থেমে গেছে, ধাপের হিসাবে আসে না।
pub fn status_step(status: &str) -> i64 {
    match status {
        "pending" => 0,
        "confirmed" => 1,
        "shipped" => 2,
        "delivered" => 3,
        _ => -1,
    }
}

// আমার order তালিকা: শুধু নিজের, সর্বশেষ আগে, প্রতি পাতায় 5টা।
// with_count দিয়ে item না এনেই item সংখ্যা।
pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let page = Order::query()
        .with_count(Order::items)
        .filter(Order::user_id.eq(user.id as i64))
        .order_by(Order::id.desc())
        .paginate(5)
        .await?;
    let rows: Vec<serde_json::Value> = page
        .items()
        .iter()
        .map(|order| {
            serde_json::json!({
                "id": order.id,
                "status": order.status,
                "status_label": status_label(&order.status),
                "total": order.total,
                "discount": order.discount,
                "coupon_code": order.coupon_code,
                "items_count": order.items.count(),
                "created_at": order.created_at,
            })
        })
        .collect();
    Ok(inertia::render(
        "MyOrders",
        props! {
            shopName => "DemoShop",
            orders => rows,
            pagination => serde_json::json!({
                "total": page.total(),
                "per_page": page.per_page(),
                "current_page": page.current_page(),
                "last_page": page.last_page(),
            }),
        },
    ))
}

// একটা order-এর বিস্তারিত: snapshot item, পুরো হিসাব, status timeline।
pub async fn show(user: Authenticated<User>, mut order: Order) -> laravel::Result<Page> {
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
        "MyOrderDetails",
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
                "status_label": status_label(&order.status),
                "status_step": status_step(&order.status),
                "created_at": order.created_at,
            }),
            items => items,
        },
    ))
}

// ── Class 27: admin order পরিচালনা ও বিক্রির হিসাব ─────────────────────
// Admin সব customer-এর order দেখে, status বদলায় নিয়ম মেনে, আর
// বিক্রির হিসাব server-এ aggregate দিয়ে বের করে। Route admin
// middleware-এর ভেতরে — customer 403, guest login page-এ।
use laravel::db;
use laravel::prelude::*;

use crate::models::{OrderItem, Product};

#[laravel::query]
pub struct AdminOrderQuery {
    #[default]
    pub q: String,
    #[default]
    pub status: String,
}

// Admin order তালিকা: status ছাঁকা, নাম/ফোন/order নম্বর দিয়ে খোঁজা,
// সর্বশেষ আগে, প্রতি পাতায় 5টা।
pub async fn admin_index(Query(query): Query<AdminOrderQuery>) -> laravel::Result<Page> {
    let status = query.status.clone();
    let q = query.q.trim().to_string();
    // ছোট সংখ্যা হলে order নম্বর, 11 অঙ্কের ফোন নম্বর হলে ফোন খোঁজা।
    let q_id: Option<i64> = if q.len() < 11 { q.parse().ok() } else { None };
    let page = Order::query()
        .with_count(Order::items)
        .when(!status.is_empty(), |query| {
            query.filter(Order::status.eq(&status))
        })
        .when_some(q_id, |query, id| query.filter(Order::id.eq(id)))
        .when(q_id.is_none() && !q.is_empty(), |query| {
            query.filter(Order::customer_name.contains(&q) | Order::phone.contains(&q))
        })
        .order_by(Order::id.desc())
        .paginate(5)
        .await?;
    let rows: Vec<serde_json::Value> = page
        .items()
        .iter()
        .map(|order| {
            serde_json::json!({
                "id": order.id,
                "customer_name": order.customer_name,
                "phone": order.phone,
                "status": order.status,
                "status_label": status_label(&order.status),
                "total": order.total,
                "coupon_code": order.coupon_code,
                "items_count": order.items.count(),
                "created_at": order.created_at,
            })
        })
        .collect();
    Ok(inertia::render(
        "AdminOrders",
        props! {
            shopName => "DemoShop",
            orders => rows,
            filters => serde_json::json!({ "q": query.q, "status": query.status }),
            pagination => serde_json::json!({
                "total": page.total(),
                "per_page": page.per_page(),
                "current_page": page.current_page(),
                "last_page": page.last_page(),
            }),
        },
    ))
}

// কোন status থেকে কোন status-এ যাওয়া যাবে — একমুখী যাত্রা।
// Cancel শুধু shipped হওয়ার আগে; delivered ও cancelled শেষ অবস্থা।
pub fn allowed_next(status: &str) -> &'static [&'static str] {
    match status {
        "pending" => &["confirmed", "cancelled"],
        "confirmed" => &["shipped", "cancelled"],
        "shipped" => &["delivered"],
        _ => &[],
    }
}

// Admin order বিস্তারিত: snapshot item, হিসাব, পরের ধাপের বোতাম।
pub async fn admin_show(mut order: Order) -> laravel::Result<Page> {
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
        "AdminOrderDetails",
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
                "status_label": status_label(&order.status),
                "status_step": status_step(&order.status),
                "allowed_next": allowed_next(&order.status),
                "created_at": order.created_at,
            }),
            items => items,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateOrderStatus {
    #[validate(required, max_length(20))]
    pub status: String,
}

// Status বদল: নিয়ম server-এ যাচাই হয়, বোতাম লুকানো নিরাপত্তা নয়।
// Cancel হলে একই transaction-এ প্রতিটা item-এর stock ফেরত যায়।
pub async fn admin_update_status(
    mut order: Order,
    Valid(form): Valid<UpdateOrderStatus>,
) -> laravel::Result<Redirect> {
    let next = form.status.trim().to_string();
    if !allowed_next(&order.status).contains(&next.as_str()) {
        inertia::flash(
            "toast",
            format!(
                "Order {} {} থেকে {} করা যাবে না — নিয়ম ভাঙা যাবে না",
                order.id, order.status, next
            ),
        )?;
        return Ok(Redirect::to(&format!("/admin/orders/{}", order.id)));
    }
    let cancelling = next == "cancelled";
    let order_id = order.id;
    let result: laravel::Result<()> = db::transaction(async |_tx| {
        if cancelling {
            order.load(Order::items).await?;
            for item in order.items.iter() {
                if let Some(product_id) = item.product_id {
                    if let Some(mut product) = Product::query()
                        .filter(Product::id.eq(product_id))
                        .first()
                        .await?
                    {
                        laravel::model::update!(product {
                            stock: product.stock + item.quantity
                        })
                        .await?;
                    }
                }
            }
        }
        laravel::model::update!(order { status: next.clone() }).await?;
        Ok(())
    })
    .await;
    match result {
        Ok(()) => {
            // Class 31: status বদলের খবর customer-এর কাছে সঙ্গে সঙ্গে —
            // app notification row + broadcast event (private channel)।
            // Broadcast queue দিয়ে যায়; ব্যর্থ হলেও status বদল সত্যি থাকে।
            let label = status_label(&next);
            let _ = laravel::model::create!(crate::models::AppNotification {
                user_id: order.user_id,
                kind: "order_status".to_string(),
                title: format!("Order #{order_id} এখন {label}"),
                body: format!("মোট {} টাকা (COD)। অবস্থা: {next}।", order.total),
                url: Some(format!("/my-orders/{order_id}")),
            })
            .await;
            let unread = crate::http::handlers::notifications::unread_count(
                order.user_id as u64,
            )
            .await;
            let _ = crate::events::OrderStatusChanged {
                order_id,
                user_id: order.user_id,
                status: next.clone(),
                status_label: label.to_string(),
                total: order.total,
                unread_count: unread,
            }
            .dispatch()
            .await;
            inertia::flash(
                "toast",
                format!("Order {order_id} এখন {next} ({})", status_label(&next)),
            )?;
        }
        Err(error) => {
            inertia::flash("toast", error.to_string())?;
        }
    }
    Ok(Redirect::to(&format!("/admin/orders/{order_id}")))
}

// বিক্রির হিসাব: সংজ্ঞা আগে পরিষ্কার —
// revenue মানে delivered order-এর মোট টাকা (COD হাতে পাওয়া),
// pipeline মানে pending+confirmed+shipped-এর মোট (এখনো পথে),
// cancelled কোনো হিসাবে আসে না।
pub async fn admin_stats() -> laravel::Result<Page> {
    let total_orders = Order::query().count().await?;
    let mut by_status = Vec::new();
    let mut delivered_revenue: i64 = 0;
    let mut pipeline_total: i64 = 0;
    for status in ["pending", "confirmed", "shipped", "delivered", "cancelled"] {
        let count = Order::query()
            .filter(Order::status.eq(status))
            .count()
            .await?;
        let sum: i64 = Order::query()
            .filter(Order::status.eq(status))
            .sum(Order::total)
            .await?
            .unwrap_or(0);
        if status == "delivered" {
            delivered_revenue = sum;
        }
        if ["pending", "confirmed", "shipped"].contains(&status) {
            pipeline_total += sum;
        }
        by_status.push(serde_json::json!({
            "status": status,
            "status_label": status_label(status),
            "count": count,
            "total": sum,
        }));
    }
    // সবচেয়ে বেশি বিক্রি: cancelled order বাদে quantity যোগ করে।
    let cancelled_ids: Vec<i64> = Order::query()
        .filter(Order::status.eq("cancelled"))
        .get()
        .await?
        .iter()
        .map(|order| order.id)
        .collect();
    let mut sold: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
    for item in OrderItem::all().await? {
        if !cancelled_ids.contains(&item.order_id) {
            *sold.entry(item.product_name.clone()).or_insert(0) += item.quantity;
        }
    }
    let mut top: Vec<(String, i64)> = sold.into_iter().collect();
    top.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let top_products: Vec<serde_json::Value> = top
        .into_iter()
        .take(5)
        .map(|(name, quantity)| serde_json::json!({ "name": name, "quantity": quantity }))
        .collect();
    // সবচেয়ে কম stock-এর পাঁচটা product — আবার আনতে হবে কিনা বোঝা যায়।
    let low_stock: Vec<serde_json::Value> = Product::query()
        .order_by(Product::stock)
        .limit(5)
        .get()
        .await?
        .iter()
        .map(|product| {
            serde_json::json!({
                "id": product.id,
                "name": product.name,
                "price": product.price,
                "stock": product.stock,
            })
        })
        .collect();
    Ok(inertia::render(
        "AdminStats",
        props! {
            shopName => "DemoShop",
            totalOrders => total_orders,
            deliveredRevenue => delivered_revenue,
            pipelineTotal => pipeline_total,
            byStatus => by_status,
            topProducts => top_products,
            lowStock => low_stock,
        },
    ))
}
