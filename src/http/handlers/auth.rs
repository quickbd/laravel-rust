use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::User;

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("auth/Login", props! { shopName => "DemoShop" })
}

pub async fn show_register() -> Page {
    inertia::render("auth/Register", props! { shopName => "DemoShop" })
}

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

pub async fn register(
    auth: Auth<User>,
    Valid(form): Valid<Register>,
) -> laravel::Result<Redirect> {
    // create! hashes the password; the plain text never reaches the database.
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;

    Ok(Redirect::to("/dashboard"))
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

pub async fn login(
    auth: Auth<User>,
    input: laravel::validation::ValidRequest<Login>,
) -> laravel::Result<Redirect> {
    // Class 30: rate limit — একই email ও IP থেকে মিনিটে 5টা ব্যর্থ চেষ্টা।
    // শুধু ব্যর্থ চেষ্টা গোনা হয়; সফল login-এ হিসাব মুছে যায়।
    // সীমা পার হলে handler চলেই না, উত্তর 429 Too Many Requests।
    let (form, request) = input.into_parts();
    let limit = laravel::rate_limit::Limit::per_minute(5);
    let key = format!("login:{}|{}", form.email, request.ip());
    laravel::rate_limit::check(&key, limit).await??;
    // Wrong email or password: validation error, JSON clients get 422.
    if let Err(error) = auth
        .attempt(&form.email, &form.password)
        .remember(form.remember)
        .await
    {
        laravel::rate_limit::hit(&key, limit).await?;
        return Err(error);
    }
    laravel::rate_limit::clear(&key).await?;

    Ok(Redirect::intended(dashboard, ()))
}

#[laravel::auth::page(home)]
pub async fn dashboard(user: Authenticated<User>) -> Page {
    inertia::render(
        "Dashboard",
        props! {
            shopName => "DemoShop",
            user => serde_json::json!({
                "id": user.id,
                "name": user.name,
                "email": user.email,
            }),
        },
    )
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(Redirect::to("/products"))
}
