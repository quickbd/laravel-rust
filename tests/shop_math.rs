// Class 32: unit test — ছোট খাঁটি function-এর পরীক্ষা।
// Application argument নেই, তাই app boot হয় না, database-ও লাগে না;
// শুধু হিসাবের নিয়ম যাচাই হয়। চালান: cargo test --test shop_math
use app::http::handlers::checkout::{delivery_and_total, discount_amount};
use app::http::handlers::orders::{allowed_next, status_label, status_step};

#[laravel::test]
fn delivery_is_60_below_5000_and_free_at_5000() {
    // 450 টাকার Water Bottle: delivery 60, মোট 510 (Class 29 homework)।
    assert_eq!(delivery_and_total(450, 0), (60, 510));
    // ছাড়ের পর ঠিক 5000 হলে delivery ফ্রি।
    assert_eq!(delivery_and_total(5500, 500), (0, 5000));
    // ছাড়ের পর 4999 হলে এখনো 60 টাকা delivery।
    assert_eq!(delivery_and_total(5499, 500), (60, 5059));
}

#[laravel::test]
fn percent_discount_respects_the_max_cap() {
    // DEMO10: 2550-এর 10% = 255, সীমা 500 ছোঁয়নি (Class 29 order)।
    assert_eq!(discount_amount("percent", 10, Some(500), 2550), 255);
    // 5230-এর 10% = 523, কিন্তু সীমা 500 — ছাড় 500-ই (Class 25 order)।
    assert_eq!(discount_amount("percent", 10, Some(500), 5230), 500);
    // সীমা না থাকলে পুরো শতকরা ছাড়।
    assert_eq!(discount_amount("percent", 10, None, 2000), 200);
}

#[laravel::test]
fn fixed_discount_never_exceeds_the_subtotal() {
    // FLAT200: 2000 বা বেশি কেনাকাটায় নির্দিষ্ট 200 টাকা ছাড়।
    assert_eq!(discount_amount("fixed", 200, None, 5230), 200);
    // ছাড় subtotal-এর বেশি হতে পারে না — দোকান উল্টো টাকা দেবে না।
    assert_eq!(discount_amount("fixed", 200, None, 150), 150);
}

#[laravel::test]
fn order_status_moves_only_forward() {
    assert_eq!(allowed_next("pending"), ["confirmed", "cancelled"]);
    assert_eq!(allowed_next("confirmed"), ["shipped", "cancelled"]);
    // পাঠানো হয়ে গেলে cancel আর নয়।
    assert_eq!(allowed_next("shipped"), ["delivered"]);
    // শেষ অবস্থা থেকে আর কোথাও যাওয়া যায় না।
    assert!(allowed_next("delivered").is_empty());
    assert!(allowed_next("cancelled").is_empty());
}

#[laravel::test]
fn status_labels_and_steps_match_the_timeline() {
    assert_eq!(status_label("pending"), "অপেক্ষায়");
    assert_eq!(status_label("confirmed"), "নিশ্চিত হয়েছে");
    assert_eq!(status_step("pending"), 0);
    assert_eq!(status_step("delivered"), 3);
    // Cancelled timeline-এর বাইরে — ধাপ -1।
    assert_eq!(status_step("cancelled"), -1);
}
