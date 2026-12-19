use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};

use crate::http::guards::current_token;
use crate::models::User;

// Class 17: EnsureAdmin middleware — দরজার পাহারাদার।
// Login করা admin হলেই ভেতরে, customer হলে 403, guest হলে 401।
#[middleware]
pub async fn ensure_admin(
    auth: Auth<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    match auth.user().await? {
        Some(user) if user.is_admin() => Ok(next.run(request).await),
        Some(_) => laravel::abort!(403),
        None => laravel::abort!(401),
    }
}

// Class 28: token-এ admin ability আছে কিনা — role admin হলেও read-only
// token দিয়ে লেখা যাবে না। Ability token-এর ক্ষমতা সীমিত রাখে।
#[middleware]
pub async fn ensure_admin_ability(
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    match current_token(&request).await? {
        Some(token) if token.can("admin") => Ok(next.run(request).await),
        _ => laravel::abort!(403),
    }
}
