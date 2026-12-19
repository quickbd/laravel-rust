// Class 32: feature test — পুরো app-এর ভেতর দিয়ে আসল request পাঠিয়ে
// পরীক্ষা। প্রতিটা test আলাদা test database পায় (refresh_database,
// src/testing.rs), শেষে সব বদল rollback — আসল demo data ছোঁয় না।
// চালান: cargo test --test demoshop_feature
use app::jobs::SendOrderConfirmation;
use app::models::{Order, Product, User};
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

async fn make_user(email: &str, role: &str) -> laravel::Result<User> {
    create!(User {
        name: "Demo Tester",
        email: email,
        role: role,
        password: "demo-password-123",
    })
    .await
}

async fn make_order(user: &User, status: &str) -> laravel::Result<Order> {
    create!(Order {
        user_id: user.id as i64,
        customer_name: "Demo Tester",
        phone: "01712345678",
        address: "Demo address, Dhaka",
        subtotal: 450,
        delivery_charge: 60,
        total: 510,
        status: status,
    })
    .await
}

#[laravel::test]
async fn guests_are_sent_to_login_from_checkout(app: Application) {
    // Login ছাড়া checkout নয় — guest login page-এ যাবে।
    app.get("/checkout").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn customers_cannot_see_another_customers_order(app: Application) -> laravel::Result<()> {
    let owner = make_user("owner@demo.example", "customer").await?;
    let stranger = make_user("stranger@demo.example", "customer").await?;
    let order = make_order(&owner, "pending").await?;

    // মালিক নিজের order দেখতে পায়।
    app.get(format!("/my-orders/{}", order.id))
        .acting_as(&owner)
        .await
        .assert_ok();
    // অন্য customer একই ঠিকানায় 404 — order আছে কিনা জানানো হয় না।
    app.get(format!("/my-orders/{}", order.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn admin_moves_status_forward_but_cannot_skip_steps(
    app: Application,
) -> laravel::Result<()> {
    let customer = make_user("buyer@demo.example", "customer").await?;
    let admin = make_user("admin@demo.example", "admin").await?;
    let order = make_order(&customer, "pending").await?;

    // Customer admin-এর কাজ করতে পারে না — 403, status বদলায় না।
    app.post(format!("/admin/orders/{}/status", order.id))
        .form([("status", "confirmed")])
        .acting_as(&customer)
        .await
        .assert_forbidden();
    app.assert_database_has("orders", json!({ "id": order.id, "status": "pending" }))
        .await;

    // Admin pending থেকে সরাসরি delivered করতে পারে না — ধাপ লাফ নয়।
    app.post(format!("/admin/orders/{}/status", order.id))
        .form([("status", "delivered")])
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.assert_database_has("orders", json!({ "id": order.id, "status": "pending" }))
        .await;

    // ঠিক ধাপে confirmed হয়।
    app.post(format!("/admin/orders/{}/status", order.id))
        .form([("status", "confirmed")])
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.assert_database_has("orders", json!({ "id": order.id, "status": "confirmed" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn api_needs_a_token_and_customer_token_cannot_write(
    app: Application,
) -> laravel::Result<()> {
    let customer = make_user("api@demo.example", "customer").await?;

    // Token ছাড়া নিজের তথ্য নয় — 401।
    app.get("/api/v1/me").await.assert_unauthorized();

    // Login করে token নেওয়া (demo password, test database-এর ভেতরে)।
    let login = app
        .post("/api/v1/login")
        .json(json!({ "email": customer.email, "password": "demo-password-123" }))
        .await;
    login.assert_created();
    let token = login.json()["data"]["token"]
        .as_str()
        .expect("login response carries a token")
        .to_string();

    // Token দিয়ে নিজের তথ্য পাওয়া যায়।
    app.get("/api/v1/me")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("data.email", customer.email.as_str());

    // কিন্তু customer token দিয়ে product লেখা যায় না — 403।
    app.post("/api/v1/products")
        .token(&token)
        .json(json!({ "name": "Demo Cap", "price": 590, "stock": 3 }))
        .await
        .assert_forbidden();
    app.assert_database_count("products", 0).await;
    Ok(())
}

#[laravel::test]
async fn cart_subtotal_uses_the_database_price(app: Application) -> laravel::Result<()> {
    let bottle = create!(Product {
        name: "Water Bottle",
        price: 450,
        stock: 150,
    })
    .await?;

    // Session-এ শুধু id আর quantity; দাম database থেকে।
    let added = app
        .post(format!("/cart/add/{}", bottle.id))
        .form([("quantity", "2")])
        .await;
    added.assert_redirect();

    // 450 x 2 = 900 subtotal cart page-এর props-এ।
    app.get("/cart")
        .with_cookies_from(&added)
        .await
        .assert_ok()
        .assert_see("900");
    Ok(())
}

#[laravel::test]
async fn checkout_queues_the_confirmation_job(app: Application) -> laravel::Result<()> {
    let customer = make_user("queue@demo.example", "customer").await?;
    let bottle = create!(Product {
        name: "Water Bottle",
        price: 450,
        stock: 150,
    })
    .await?;

    // Fake queue: job আসলে চলে না, শুধু লেখা থাকে কোনটা পাঠানো হলো।
    // তাই test-এ আসল email যাওয়ার প্রশ্নই ওঠে না।
    let queue = queue::fake();

    let added = app
        .post(format!("/cart/add/{}", bottle.id))
        .form([("quantity", "1")])
        .acting_as(&customer)
        .await;
    app.post("/checkout")
        .form([
            ("customer_name", "Demo Tester"),
            ("phone", "01712345678"),
            ("address", "Demo address, Dhaka"),
            ("coupon_code", ""),
        ])
        .acting_as(&customer)
        .with_cookies_from(&added)
        .await
        .assert_redirect();

    // Order হয়েছে, মোট 510, আর confirmation job queue-তে গেছে একবার।
    app.assert_database_has("orders", json!({ "total": 510, "status": "pending" }))
        .await;
    queue.assert_pushed_times::<SendOrderConfirmation>(1);
    Ok(())
}

#[laravel::test]
async fn guests_can_browse_the_shop(app: Application) {
    // Homework-এর উত্তর: দোকান দেখতে login লাগে না, checkout-এ লাগে।
    app.get("/shop").await.assert_ok();
}
