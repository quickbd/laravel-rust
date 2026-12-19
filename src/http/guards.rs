use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;
use sha2::{Digest, Sha256};

use crate::models::{ApiToken, User};

// Class 28: bearer token guard — Authorization: Bearer <token> header পড়ে,
// token-এর SHA-256 hash মিলিয়ে user খোঁজে। Session cookie এখানে চলে না।
// মেয়াদ শেষ token-এ user পাওয়া যায় না, উত্তর 401।
#[singleton]
pub struct ApiTokens;

pub fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token))
}

pub async fn current_token(request: &Request) -> laravel::Result<Option<ApiToken>> {
    let Some(token) = request.bearer_token() else {
        return Ok(None);
    };
    let found = ApiToken::first_where(ApiToken::token_hash.eq(hash_token(token))).await?;
    Ok(match found {
        Some(t) if t.expires_at.is_none_or(|e| e > laravel::now().timestamp()) => Some(t),
        _ => None,
    })
}

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(token) = current_token(request).await? else {
            return Ok(None);
        };
        User::query()
            .filter(User::id.eq(token.user_id as u64))
            .first()
            .await
    }
}
