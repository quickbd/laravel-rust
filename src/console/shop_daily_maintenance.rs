use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::{ApiToken, AppNotification, Coupon, Product, User};

/// Class 30: প্রতিদিনের দোকান-পরিষ্কার — scheduler প্রতিদিন 02:00 UTC
/// (ঢাকায় সকাল 8টা) এই command চালায়। হাতে পরীক্ষা করতে সরাসরিও চালানো যায়:
/// laravel shop:daily-maintenance
#[command("shop:daily-maintenance")]
pub async fn shop_daily_maintenance(console: &mut Console) -> laravel::Result<()> {
    let summary = run_daily_maintenance().await?;
    console.info(summary);
    Ok(())
}

pub async fn run_daily_maintenance() -> laravel::Result<String> {
    // 1) মেয়াদ শেষ coupon নিজে থেকে বন্ধ — checkout-এ এমনিতেই আটকায়,
    //    তবু তালিকা পরিষ্কার থাকলে admin-এর হিসাব সহজ।
    let mut coupons_off = 0;
    for mut coupon in Coupon::all().await? {
        let expired = coupon
            .expires_at
            .is_some_and(|expires_at| expires_at < laravel::now().timestamp());
        if expired && coupon.is_active {
            laravel::model::update!(coupon { is_active: false }).await?;
            coupons_off += 1;
        }
    }

    // 2) মেয়াদ শেষ API token মুছে ফেলা — guard এমনিতেই 401 দেয়,
    //    তবু মরা token table-এ জমিয়ে রাখা ভালো অভ্যাস নয়।
    let mut tokens_removed = 0;
    for token in ApiToken::all().await? {
        let expired = token
            .expires_at
            .is_some_and(|expires_at| expires_at < laravel::now().timestamp());
        if expired {
            token.delete().await?;
            tokens_removed += 1;
        }
    }

    // 3) কম stock-এর খবর admin-দের notification-এ — তবে আগেরটা
    //    unread থাকলে আবার নয়, নইলে প্রতিদিন একই খবরে ভরে যাবে।
    let low_stock: Vec<Product> = Product::query()
        .filter(Product::stock.le(15))
        .order_by(Product::stock)
        .get()
        .await?;
    let mut notified = 0;
    if !low_stock.is_empty() {
        let names = low_stock
            .iter()
            .map(|p| format!("{} (stock {})", p.name, p.stock))
            .collect::<Vec<_>>()
            .join(", ");
        let admins = User::query().filter(User::role.eq("admin")).get().await?;
        for admin in admins {
            let unread = AppNotification::query()
                .filter(
                    AppNotification::user_id.eq(admin.id as i64)
                        & AppNotification::kind.eq("daily_low_stock")
                        & AppNotification::read_at.is_null(),
                )
                .count()
                .await?;
            if unread == 0 {
                create!(AppNotification {
                    user_id: admin.id as i64,
                    kind: "daily_low_stock".to_string(),
                    title: "কম stock-এর দৈনিক খবর".to_string(),
                    body: format!("Stock কম: {names}। আবার আনতে হবে কিনা দেখুন।"),
                    url: Some("/admin/stats".to_string()),
                })
                .await?;
                notified += 1;
            }
        }
    }

    Ok(format!(
        "Daily maintenance: expired coupons off {coupons_off}, expired tokens removed {tokens_removed}, low-stock products {}, admin notified {notified}",
        low_stock.len()
    ))
}
