use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::cart::cart_count;
use crate::http::handlers::notifications::unread_count;
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        // Class 20: প্রতিটা page-এ login করা user (শুধু id, নাম, role) —
        // navigation role অনুযায়ী বদলায়। Password hash কখনো পাঠানো হয় না।
        let user: Option<User> = request.user().await?;
        // Class 29: navigation-এ unread notification সংখ্যা।
        let unread = match &user {
            Some(user) => unread_count(user.id).await,
            None => 0,
        };
        let auth_user = user.map(|user| {
            json!({ "id": user.id, "name": user.name, "role": user.role })
        });
        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            auth => json!({ "user": auth_user }),
            // Class 24: navigation-এ cart-এর মোট quantity।
            cartCount => request.session().map(|session| cart_count(session)).unwrap_or(0),
            unreadNotifications => unread,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
