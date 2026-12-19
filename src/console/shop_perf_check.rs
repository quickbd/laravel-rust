use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Once;
use std::time::Instant;

use laravel::console::{Console, command};
use laravel::db;

use crate::models::Product;

// Class 33: N+1 ধরা — db::listen দিয়ে আসল query গোনা।
// প্রথমে product তালিকা, তারপর প্রতিটার category আলাদা করে load
// (lazy) বনাম একসঙ্গে with() (eager)। সংখ্যাই প্রমাণ।
static QUERY_COUNT: AtomicUsize = AtomicUsize::new(0);
static LISTENER: Once = Once::new();

fn count_queries() {
    LISTENER.call_once(|| {
        db::listen(|_query| {
            QUERY_COUNT.fetch_add(1, Ordering::Relaxed);
        });
    });
}

/// Class 33 demo: lazy বনাম eager loading-এ কয়টা query চলে গুনে দেখানো।
#[command("shop:perf-check")]
pub async fn shop_perf_check(console: &mut Console) -> laravel::Result<()> {
    count_queries();

    // Lazy: ১টা query-তে product, তারপর প্রতিটার জন্য আলাদা query।
    QUERY_COUNT.store(0, Ordering::Relaxed);
    let started = Instant::now();
    let mut products = Product::query().order_by(Product::id).get().await?;
    let mut names = Vec::new();
    for product in &mut products {
        product.load(Product::category).await?;
        names.push(
            product
                .category
                .as_ref()
                .map(|c| c.name.clone())
                .unwrap_or_else(|| "No category".to_string()),
        );
    }
    let lazy_ms = started.elapsed().as_secs_f64() * 1000.0;
    let lazy_queries = QUERY_COUNT.load(Ordering::Relaxed);
    console.info(format!(
        "Lazy loading: {} products, {} queries, {:.2} ms",
        products.len(),
        lazy_queries,
        lazy_ms
    ));

    // Eager: with() দিয়ে product আর category একসঙ্গে।
    QUERY_COUNT.store(0, Ordering::Relaxed);
    let started = Instant::now();
    let products = Product::query()
        .with(Product::category)
        .order_by(Product::id)
        .get()
        .await?;
    let eager_names: Vec<String> = products
        .iter()
        .map(|p| {
            p.category
                .as_ref()
                .map(|c| c.name.clone())
                .unwrap_or_else(|| "No category".to_string())
        })
        .collect();
    let eager_ms = started.elapsed().as_secs_f64() * 1000.0;
    let eager_queries = QUERY_COUNT.load(Ordering::Relaxed);
    console.info(format!(
        "Eager loading: {} products, {} queries, {:.2} ms",
        products.len(),
        eager_queries,
        eager_ms
    ));
    console.info(format!(
        "Same category names both ways: {}",
        names == eager_names
    ));
    Ok(())
}
