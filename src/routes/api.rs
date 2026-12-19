use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::guards::ApiTokens;
use crate::http::handlers::{api_v1, categories, products, reports, shop};
use crate::http::middleware::{ensure_admin, ensure_admin_ability};

pub fn routes(route: &mut Router) {
    route.get("/version", async || {
        Json(serde_json::json!({ "laravel": laravel::VERSION }))
    });

    // Class 28: versioned REST API — নতুন client সবসময় /api/v1 ব্যবহার করবে।
    // ভবিষ্যতে আকার বদলালে /api/v2 আসবে, v1 পুরনো app-এর জন্য থেকে যাবে।
    route
        .prefix("/v1")
        // Class 30: API-র গতি সীমা — প্রতি client মিনিটে 60টা request,
        // উত্তরে X-RateLimit header, পার হলে 429।
        .middleware(Throttle::per_minute(60).bucket("api-v1"))
        .group(|route| {
        // পড়া সবার জন্য খোলা।
        route.get("/products", api_v1::products);
        route.get("/products/{product}", api_v1::product);
        route.get("/categories", api_v1::categories);
        // Token নেওয়া: email ও password দিয়ে।
        route.post("/login", api_v1::login);
        // Bearer token লাগবে — token না থাকলে 401।
        route
            .middleware(Authenticate::via::<ApiTokens>())
            .group(|route| {
                route.get("/me", api_v1::me);
                route.get("/my-orders", api_v1::my_orders);
                route.post("/logout", api_v1::logout);
                // লেখা শুধু admin — customer token-এ 403।
                route.middleware((ensure_admin, ensure_admin_ability)).group(|route| {
                    route.post("/products", api_v1::store_product);
                    route.patch("/products/{product}", api_v1::update_product);
                    route.delete("/products/{product}", api_v1::destroy_product);
                });
            });
    });

    // পুরনো unversioned ঠিকানা: পড়া এখনো খোলা (deprecated — নতুন কাজে v1),
    // কিন্তু লেখার route-গুলো Class 28 থেকে admin token ছাড়া চলবে না।
    // Class 17-এর সীমাবদ্ধতা, খোলা API write, এখানেই বন্ধ হলো।
    route.get("/products", products::index_api);
    route.get("/products/{product}", shop::product_json);
    route.get("/search", shop::search);
    route.post("/cart/add", shop::cart_add);
    route.get("/products-list", products::index_query);
    route.get("/categories", categories::index_api);
    route.get("/categories/{category}", categories::show_api);
    route.get("/reports/products", reports::products_summary);
    route
        .middleware((Authenticate::via::<ApiTokens>(), ensure_admin))
        .group(|route| {
            route.post("/products", products::store_api);
            route.patch("/products/{product}", products::update_api);
            route.delete("/products/{product}", products::destroy_api);
            route.post("/categories", categories::store_api);
            route.delete("/categories/{category}", categories::destroy_api);
            route.post("/demo/transaction-success", reports::transaction_success);
            route.post("/demo/transaction-rollback", reports::transaction_rollback);
        });
}
