use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{AppNotification, User};

// Class 29: নিজের notification তালিকা — শুধু নিজেরগুলো, সর্বশেষ আগে।
// Unread সংখ্যা navigation-এর shared prop-এও যায়।
pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let rows = AppNotification::query()
        .filter(AppNotification::user_id.eq(user.id as i64))
        .order_by(AppNotification::id.desc())
        .limit(20)
        .get()
        .await?;
    let unread = AppNotification::query()
        .filter(
            AppNotification::user_id.eq(user.id as i64)
                & AppNotification::read_at.is_null(),
        )
        .count()
        .await?;
    let items: Vec<serde_json::Value> = rows
        .iter()
        .map(|n| {
            serde_json::json!({
                "id": n.id,
                "kind": n.kind,
                "title": n.title,
                "body": n.body,
                "url": n.url,
                "read": n.read_at.is_some(),
                "created_at": n.created_at,
            })
        })
        .collect();
    Ok(inertia::render(
        "Notifications",
        props! {
            shopName => "DemoShop",
            notifications => items,
            unreadCount => unread,
        },
    ))
}

// একটা notification পড়া হিসেবে চিহ্নিত — অন্যেরটা হলে 404।
pub async fn mark_read(
    user: Authenticated<User>,
    mut notification: AppNotification,
) -> laravel::Result<Redirect> {
    laravel::abort_if(notification.user_id != user.id as i64, 404)?;
    if notification.read_at.is_none() {
        laravel::model::update!(notification { read_at: Some(laravel::now()) }).await?;
    }
    Ok(Redirect::to("/notifications"))
}

// সব notification একসঙ্গে পড়া হিসেবে চিহ্নিত।
pub async fn mark_all_read(user: Authenticated<User>) -> laravel::Result<Redirect> {
    let unread = AppNotification::query()
        .filter(
            AppNotification::user_id.eq(user.id as i64)
                & AppNotification::read_at.is_null(),
        )
        .get()
        .await?;
    for mut notification in unread {
        laravel::model::update!(notification { read_at: Some(laravel::now()) }).await?;
    }
    inertia::flash("toast", "সব notification পড়া হয়েছে".to_string())?;
    Ok(Redirect::to("/notifications"))
}

// Navigation-এর unread সংখ্যা (shared prop)।
pub async fn unread_count(user_id: u64) -> u64 {
    AppNotification::query()
        .filter(
            AppNotification::user_id.eq(user_id as i64)
                & AppNotification::read_at.is_null(),
        )
        .count()
        .await
        .unwrap_or(0)
}
