use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{auth, cart, categories, checkout, notifications, orders, products, shop};
use crate::http::middleware::ensure_admin;

pub fn routes(route: &mut Router) {
    // Class 20: home page এখন আসল shop-এর মুখ (category + সর্বশেষ product)।
    route.get("/", shop::home);
    route.get("/greeting", async || "আসসালামু আলাইকুম! DemoShop-এ স্বাগতম।");
    route.get("/products", products::index);
    route.get("/products/{product}", products::show);
    route.get("/products/{id}/link", products::link);
    // Class 17: product তৈরি/বদল/মোছা শুধু admin-এর।
    // Authenticate আগে (guest হলে login), তারপর ensure_admin (customer হলে 403)।
    route
        .middleware((Authenticate, ensure_admin))
        .group(|route| {
            route.get("/products/create", products::create);
            route.post("/products", products::store_admin);
            route.get("/products/{product}/edit", products::edit);
            route.post("/products/{product}/update", products::update_admin);
            route.post("/products/{product}/delete", products::destroy);
            // Class 18: ছবি upload-ও শুধু admin-এর কাজ।
            route.post("/products/{product}/image", products::upload_image);
            // Class 21: admin product তালিকা — খোঁজা, ছাঁকা, pagination।
            route.get("/admin/products", products::admin_index);
            // Class 20: category পরিচালনাও শুধু admin-এর।
            route.get("/admin/categories", categories::admin_index);
            // Class 27: admin order পরিচালনা ও বিক্রির হিসাব।
            route.get("/admin/orders", orders::admin_index);
            route.get("/admin/orders/{order}", orders::admin_show);
            route.post("/admin/orders/{order}/status", orders::admin_update_status);
            route.get("/admin/stats", orders::admin_stats);
            route.post("/admin/categories", categories::store_web);
            route.post("/admin/categories/{category}/update", categories::update_web);
            route.post("/admin/categories/{category}/delete", categories::destroy_web);
        });
    // Class 18: private invoice download — login করা user হলেই চলবে।
    route.middleware(Authenticate).group(|route| {
        route.get("/products/{product}/invoice", products::invoice);
    });
    // Class 22: /shop এখন আসল customer shop page (আগে redirect ছিল)।
    route.get("/shop", shop::shop);
    // Class 24: session cart — guest-ও ব্যবহার করতে পারে, login লাগে না।
    // Session-এ শুধু product id আর quantity; দাম database থেকে।
    route.get("/cart", cart::index);
    route.post("/cart/add/{product}", cart::add);
    route.post("/cart/update/{product}", cart::update);
    route.post("/cart/remove/{product}", cart::remove);
    route.post("/cart/clear", cart::clear);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });
    // Class 25: checkout-এ login লাগবে; guest-এর cart session-এ থেকে যায়।
    route.middleware(Authenticate).group(|route| {
        route.get("/checkout", checkout::index);
        route.post("/checkout", checkout::store);
        route.get("/checkout/success/{order}", checkout::success);
        // Class 26: customer-এর নিজের order history (ownership handler-এ)।
        route.get("/my-orders", orders::index);
        // Class 29: নিজের notification তালিকা ও পড়া চিহ্নিত করা।
        route.get("/notifications", notifications::index);
        route.post("/notifications/{app_notification}/read", notifications::mark_read);
        route.post("/notifications/read-all", notifications::mark_all_read);
        route.get("/my-orders/{order}", orders::show);
        route.get("/dashboard", auth::dashboard);
        route.post("/logout", auth::logout);
    });

    route.fallback(async || laravel::abort(404));
}
