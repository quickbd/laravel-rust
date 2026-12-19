use laravel::model::model;
use laravel::time::Timestamp;

// Class 28: ApiToken model — database-এ শুধু token-এর SHA-256 hash।
// আসল token login-এর উত্তরে একবারই দেখানো হয়, পরে আর পাওয়া যায় না।
#[model(table = "personal_access_tokens")]
pub struct ApiToken {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    #[default]
    pub abilities: String,
    #[default]
    pub last_used_at: Option<Timestamp>,
    #[default]
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ApiToken {
    pub fn can(&self, ability: &str) -> bool {
        self.abilities.split(',').any(|a| a.trim() == ability)
    }
}
