use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Category, Product, ProductPolicy, User};

// Class 12: shop page এখন database থেকে পড়ে (আগে code-এ লেখা demo তালিকা ছিল)।
pub async fn index() -> laravel::Result<Page> {
    let products = Product::query()
        .with(Product::category)
        .order_by(Product::id)
        .get()
        .await?;
    Ok(inertia::render(
        "Products",
        props! { shopName => "DemoShop", products => products },
    ))
}

// Class 23: product details page — route model binding-এ product,
// category eager load, একই category-র related product (নিজেকে বাদে, সর্বোচ্চ 4)।
// Cart-এ যোগ করা Class 24-এ; আজ quantity শুধু page-এর state।
pub async fn show(mut product: Product) -> laravel::Result<Page> {
    product.load(Product::category).await?;
    let category = match &*product.category {
        Some(category) => Some(serde_json::json!({
            "id": category.id,
            "name": category.name,
        })),
        None => None,
    };
    // Related: একই category, নিজের id বাদে (ne), সর্বশেষ আগে, limit 4।
    // Category না থাকলে related খালি তালিকা, error নয়।
    let related = match product.category_id {
        Some(category_id) => {
            Product::query()
                .with(Product::category)
                .filter(
                    Product::category_id.eq(category_id) & Product::id.ne(product.id),
                )
                .order_by(Product::id.desc())
                .limit(4)
                .get()
                .await?
        }
        None => Vec::new(),
    };
    let related_rows: Vec<serde_json::Value> = related
        .iter()
        .map(|item| {
            serde_json::json!({
                "id": item.id,
                "name": item.name,
                "price": item.price,
                "stock": item.stock,
                "stock_status": stock_status(item.stock),
                "image_path": item.image_path,
                "category": item.category.as_ref().map(|c| c.name.clone()),
            })
        })
        .collect();
    Ok(inertia::render(
        "ProductDetails",
        props! {
            shopName => "DemoShop",
            product => serde_json::json!({
                "id": product.id,
                "name": product.name,
                "price": product.price,
                "stock": product.stock,
                "stock_status": stock_status(product.stock),
                "image_path": product.image_path,
                "category": category,
            }),
            relatedProducts => related_rows,
        },
    ))
}

pub async fn link(Params(id): Params<i64>) -> laravel::Result<String> {
    Ok(format!("Link to product {id}: {}", route!(show, id)?))
}

// Class 10 form + validation, Class 12 থেকে database-এ save হয়।
#[laravel::input(fills = Product)]
#[validate(anyone)]
pub struct StoreProduct {
    #[validate(required, min_length(3), max_length(255))]
    pub name: String,
    #[validate(required, min_value(1), max_value(1000000))]
    pub price: i64,
    #[validate(required, min_value(0), max_value(10000))]
    pub stock: i64,
    // Class 14: category থাকলে সেটা আসলেই database-এ থাকতে হবে (exists)।
    #[validate(exists(Category::id))]
    pub category_id: Option<i64>,
    // seller_email আর description form-এ যাচাই হয়, কিন্তু products table-এ
    // column নেই বলে fill skip — database-এ লেখা হয় না।
    #[fill(skip)]
    #[validate(required, email, max_length(255))]
    pub seller_email: String,
    #[fill(skip)]
    #[validate(max_length(1000))]
    pub description: Option<String>,
}

// Class 21: create form-এ category বাছাইয়ের তালিকা লাগবে।
pub async fn create() -> laravel::Result<Page> {
    let categories = Category::query().order_by(Category::id).get().await?;
    Ok(inertia::render(
        "CreateProduct",
        props! { shopName => "DemoShop", categories => categories },
    ))
}

pub async fn store(Valid(form): Valid<StoreProduct>) -> laravel::Result<Redirect> {
    let product = create!(Product { ..&form }).await?;
    crate::http::handlers::categories::forget_category_cache().await?;
    inertia::flash(
        "toast",
        format!("Saved {} (id {}) to the database", product.name, product.id),
    )?;
    Ok(Redirect::to("/products"))
}

pub async fn store_api(
    Valid(form): Valid<StoreProduct>,
) -> laravel::Result<laravel::http::Created<serde_json::Value>> {
    let product = create!(Product { ..&form }).await?;
    Ok(laravel::http::Created(serde_json::json!({
        "message": "Product saved to the database",
        "id": product.id,
        "name": product.name,
        "price": product.price,
        "stock": product.stock,
        "category_id": product.category_id,
        "seller_email": form.seller_email,
        "demo": true,
    })))
}

// Class 12: API দিয়ে সব product পড়া (database থেকে)।
pub async fn index_api() -> laravel::Result<Json<serde_json::Value>> {
    let products = Product::query()
        .with(Product::category)
        .order_by(Product::id)
        .get()
        .await?;
    Ok(Json(serde_json::json!({
        "count": products.len(),
        "products": products,
        "demo": true,
    })))
}

// Class 13: update — একই validation, তারপর update! দিয়ে row বদলানো।
#[laravel::input(fills = Product)]
#[validate(anyone)]
pub struct UpdateProduct {
    #[validate(required, min_length(3), max_length(255))]
    pub name: String,
    #[validate(required, min_value(1), max_value(1000000))]
    pub price: i64,
    #[validate(required, min_value(0), max_value(10000))]
    pub stock: i64,
    #[validate(exists(Category::id))]
    pub category_id: Option<i64>,
}

// Class 17: policy দিয়ে can যাচাই — frontend-এ delete button
// দেখাবো কিনা তার জন্য। আসল পাহারা middleware-এ (route-এ)।
pub async fn edit(
    user: Authenticated<User>,
    product: Product,
) -> laravel::Result<Page> {
    let can_delete = user.can(ProductPolicy::delete, &product).await?;
    // Class 21: edit form-এও category বাছাইয়ের তালিকা।
    let categories = Category::query().order_by(Category::id).get().await?;
    Ok(inertia::render(
        "EditProduct",
        props! { shopName => "DemoShop", product => product, canDelete => can_delete, categories => categories },
    ))
}

pub async fn update(
    mut product: Product,
    Valid(form): Valid<UpdateProduct>,
) -> laravel::Result<Redirect> {
    laravel::model::update!(product { ..&form }).await?;
    crate::http::handlers::categories::forget_category_cache().await?;
    inertia::flash(
        "toast",
        format!("Updated {} (id {})", product.name, product.id),
    )?;
    Ok(Redirect::to("/products"))
}

pub async fn update_api(
    mut product: Product,
    Valid(form): Valid<UpdateProduct>,
) -> laravel::Result<Json<serde_json::Value>> {
    laravel::model::update!(product { ..&form }).await?;
    Ok(Json(serde_json::json!({
        "message": "Product updated",
        "id": product.id,
        "name": product.name,
        "price": product.price,
        "stock": product.stock,
        "category_id": product.category_id,
        "demo": true,
    })))
}

// Class 13: delete — delete() model-টাকেই consume করে, পরে আর ব্যবহার করা যায় না।
pub async fn destroy(product: Product) -> laravel::Result<Redirect> {
    let name = product.name.clone();
    // Class 18: product মুছলে তার ছবির file-ও মুছে ফেলা।
    if let Some(path) = &product.image_path {
        laravel::storage::disk("public")?.delete(path).await?;
    }
    product.delete().await?;
    crate::http::handlers::categories::forget_category_cache().await?;
    inertia::flash("toast", format!("Deleted {name}"))?;
    // Class 21: মোছার পর admin তালিকায় ফেরত।
    Ok(Redirect::to("/admin/products"))
}

pub async fn destroy_api(product: Product) -> laravel::Result<Json<serde_json::Value>> {
    let (id, name) = (product.id, product.name.clone());
    product.delete().await?;
    crate::http::handlers::categories::forget_category_cache().await?;
    Ok(Json(serde_json::json!({
        "message": "Product deleted",
        "id": id,
        "name": name,
        "demo": true,
    })))
}

// Class 13: search + filter + sort + pagination এক query-তে।
#[laravel::query]
pub struct ProductListQuery {
    #[default]
    pub q: String,
    pub max_price: Option<i64>,
    #[default]
    pub sort: String,
    pub per_page: Option<u64>,
}

pub async fn index_query(
    Query(query): Query<ProductListQuery>,
) -> laravel::Result<Json<serde_json::Value>> {
    let max_price = query.max_price.unwrap_or(i64::MAX);
    let per_page = query.per_page.unwrap_or(10).clamp(1, 50);
    let base = Product::query()
        .filter(Product::name.contains(&query.q) & Product::price.le(max_price));
    let page = match query.sort.as_str() {
        "price_asc" => base.order_by(Product::price).paginate(per_page).await?,
        "price_desc" => base.order_by(Product::price.desc()).paginate(per_page).await?,
        "name" => base.order_by(Product::name).paginate(per_page).await?,
        _ => base.order_by(Product::id).paginate(per_page).await?,
    };
    Ok(Json(serde_json::json!({
        "total": page.total(),
        "per_page": page.per_page(),
        "current_page": page.current_page(),
        "last_page": page.last_page(),
        "products": page.items(),
        "demo": true,
    })))
}

// Class 18: product-এর ছবি upload। image rule file-এর ভেতরের
// contents দেখে যাচাই করে — নাম বদলে text file দিলে চলবে না।
// সর্বোচ্চ 2048 kilobyte, মানে প্রায় 2 MB।
#[laravel::input]
#[validate(authenticated)]
pub struct UploadProductImage {
    #[validate(required, image, max_kilobytes(2048))]
    pub image: laravel::http::UploadedFile,
}

pub async fn upload_image(
    mut product: Product,
    Valid(form): Valid<UploadProductImage>,
) -> laravel::Result<Redirect> {
    // store() নিজে random নাম বানায়, extension contents থেকে নেয়।
    // user-এর দেওয়া আসল নাম কখনো বিশ্বাস করা হয় না।
    let path = form.image.store("products").disk("public").await?;
    let old_path = product.image_path.clone();
    laravel::model::update!(product { image_path: Some(path.clone()) }).await?;
    // নতুন ছবি save হওয়ার পর পুরনো file মুছে ফেলা — অকেজো file জমবে না।
    if let Some(old) = old_path {
        laravel::storage::disk("public")?.delete(&old).await?;
    }
    inertia::flash(
        "toast",
        format!("Image saved for {} at /storage/{path}", product.name),
    )?;
    Ok(Redirect::to("/products"))
}

// Class 18: private file — invoice public disk-এ নয়, default local
// disk-এ (storage/app/private)। সরাসরি URL নেই; login করা user-ই
// এই handler দিয়ে download করতে পারবে।
pub async fn invoice(
    _user: Authenticated<User>,
    product: Product,
) -> laravel::Result<laravel::storage::FileResponse> {
    let path = format!("invoices/product-{}.txt", product.id);
    if laravel::storage::missing(&path).await? {
        laravel::storage::put(
            &path,
            format!(
                "DemoShop invoice (demo data)\nProduct: {}\nPrice: {} taka\n",
                product.name, product.price
            ),
        )
        .await?;
    }
    Ok(laravel::storage::download(&path)?.name("invoice-demo.txt"))
}

// ── Class 21: Admin product management ──────────────────────────────
// এক জায়গা থেকে সব product: খোঁজা, category ছাঁকা, stock অবস্থা,
// পাতায় পাতায় ভাগ (pagination)। সব route admin middleware-এর ভেতরে।

#[laravel::query]
pub struct AdminProductQuery {
    #[default]
    pub q: String,
    pub category_id: Option<i64>,
    #[default]
    pub stock: String,
}

// stock অবস্থা server-এ হিসাব: 0 হলে শেষ, 5 বা কম হলে কম, নইলে ঠিক আছে।
fn stock_status(stock: i64) -> &'static str {
    if stock <= 0 {
        "out"
    } else if stock <= 5 {
        "low"
    } else {
        "ok"
    }
}

pub async fn admin_index(Query(query): Query<AdminProductQuery>) -> laravel::Result<Page> {
    let stock_filter = query.stock.clone();
    let page = Product::query()
        .with(Product::category)
        .filter(Product::name.contains(&query.q))
        // when_some: category বাছাই থাকলেই শর্ত, না থাকলে সব।
        .when_some(query.category_id, |q, category_id| {
            q.filter(Product::category_id.eq(category_id))
        })
        .when(stock_filter == "out", |q| q.filter(Product::stock.eq(0)))
        .when(stock_filter == "low", |q| {
            q.filter(Product::stock.between(1, 5))
        })
        .order_by(Product::id.desc())
        .paginate(8)
        .await?;
    let rows: Vec<serde_json::Value> = page
        .items()
        .iter()
        .map(|product| {
            serde_json::json!({
                "id": product.id,
                "name": product.name,
                "price": product.price,
                "stock": product.stock,
                "stock_status": stock_status(product.stock),
                "image_path": product.image_path,
                "category": product.category.as_ref().map(|c| c.name.clone()),
            })
        })
        .collect();
    let categories = Category::query().order_by(Category::id).get().await?;
    Ok(inertia::render(
        "AdminProducts",
        props! {
            shopName => "DemoShop",
            products => rows,
            categories => categories,
            filters => serde_json::json!({
                "q": query.q,
                "category_id": query.category_id,
                "stock": query.stock,
            }),
            pagination => serde_json::json!({
                "total": page.total(),
                "per_page": page.per_page(),
                "current_page": page.current_page(),
                "last_page": page.last_page(),
            }),
        },
    ))
}

// Class 21: admin create form — category বাছাই + ছবি একই form-এ।
// ছবি optional: না দিলেও product তৈরি হবে, পরে edit থেকে দেওয়া যাবে।
#[laravel::input(fills = Product)]
#[validate(authenticated)]
pub struct StoreProductAdmin {
    #[validate(required, min_length(3), max_length(255))]
    pub name: String,
    #[validate(required, min_value(1), max_value(1000000))]
    pub price: i64,
    #[validate(required, min_value(0), max_value(10000))]
    pub stock: i64,
    #[validate(required, exists(Category::id))]
    pub category_id: Option<i64>,
    #[fill(skip)]
    #[validate(image, max_kilobytes(2048))]
    pub image: Option<laravel::http::UploadedFile>,
}

pub async fn store_admin(Valid(form): Valid<StoreProductAdmin>) -> laravel::Result<Redirect> {
    let mut product = create!(Product { ..&form }).await?;
    if let Some(image) = &form.image {
        let path = image.store("products").disk("public").await?;
        laravel::model::update!(product { image_path: Some(path) }).await?;
    }
    crate::http::handlers::categories::forget_category_cache().await?;
    inertia::flash(
        "toast",
        format!("Saved {} (id {}) to the database", product.name, product.id),
    )?;
    Ok(Redirect::to("/admin/products"))
}

// Class 21: admin edit — দাম, stock, category, ছবি বদল এক form-এ।
// ছবি না দিলে পুরনো ছবি থাকে; দিলে নতুন বসে, পুরনো file মোছে।
#[laravel::input(fills = Product)]
#[validate(authenticated)]
pub struct UpdateProductAdmin {
    #[validate(required, min_length(3), max_length(255))]
    pub name: String,
    #[validate(required, min_value(1), max_value(1000000))]
    pub price: i64,
    #[validate(required, min_value(0), max_value(10000))]
    pub stock: i64,
    #[validate(required, exists(Category::id))]
    pub category_id: Option<i64>,
    #[fill(skip)]
    #[validate(image, max_kilobytes(2048))]
    pub image: Option<laravel::http::UploadedFile>,
}

pub async fn update_admin(
    mut product: Product,
    Valid(form): Valid<UpdateProductAdmin>,
) -> laravel::Result<Redirect> {
    laravel::model::update!(product { ..&form }).await?;
    if let Some(image) = &form.image {
        let path = image.store("products").disk("public").await?;
        let old_path = product.image_path.clone();
        laravel::model::update!(product { image_path: Some(path) }).await?;
        if let Some(old) = old_path {
            laravel::storage::disk("public")?.delete(&old).await?;
        }
    }
    crate::http::handlers::categories::forget_category_cache().await?;
    inertia::flash(
        "toast",
        format!("Updated {} (id {})", product.name, product.id),
    )?;
    Ok(Redirect::to("/admin/products"))
}
