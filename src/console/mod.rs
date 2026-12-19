mod demo_broken_job;
mod shop_perf_check;
mod shop_daily_maintenance;
mod demo_order_confirmation;
mod inspire;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    // Class 30: প্রতিদিন 02:00 UTC (ঢাকায় সকাল 8টা) দোকান-পরিষ্কার —
    // মেয়াদ শেষ coupon বন্ধ, মরা token মোছা, কম stock-এর খবর admin-কে।
    // Server-এ একটাই cron লাগে: প্রতি মিনিটে schedule:run।
    schedule
        .command("shop:daily-maintenance")
        .daily_at("02:00")
        .without_overlapping();
    // মেয়াদ শেষ cache row ঘণ্টায় ঘণ্টায় পরিষ্কার।
    schedule.command("cache:prune").hourly();
}
