use laravel::db::seeder;
use laravel::model::create;
use laravel::time::{Dates, ToSpan};

use crate::models::{Category, Coupon, Product};

// Class 15: DemoShop-এর নমুনা data এক command-এ বসানো।
// Class 20: project-এর জন্য catalogue বড় করা হলো — 5 category, 16 product।
// update_or_create নাম মিলিয়ে খোঁজে: থাকলে update, না থাকলে তৈরি।
// তাই এই seeder বারবার চালালেও duplicate row হবে না। তবে মনে রাখবেন:
// আবার চালালে দাম ও stock seed-এর মানে ফিরে যাবে — আসল দোকানের
// data-তে demo seeder চালানো যাবে না।
#[seeder(without_events)]
pub async fn demo_shop() -> laravel::Result<()> {
    let mut category_ids = Vec::new();
    for name in ["Shoes", "Fashion", "Electronics", "Bags", "Home"] {
        let category = Category::update_or_create(
            Category::name.eq(name),
            create!(Category { .. }),
        )
        .await?;
        category_ids.push(category.id);
    }

    // (name, price, stock, category index, demo image path)
    // সব দাম integer টাকায়, সব data নমুনা (Demo)। ছবি নিজের বানানো demo ছবি,
    // storage/app/public/products/ folder-এ রাখা।
    let products: [(&str, i64, i64, usize, Option<&str>); 16] = [
        ("Running Shoes (Demo)", 2290, 15, 0, None),
        ("Formal Shoes (Demo)", 2890, 20, 0, Some("products/demo-formal-shoes.jpg")),
        ("Sneakers (Demo)", 1990, 30, 0, None),
        ("Cotton T-Shirt (Demo)", 650, 120, 1, None),
        ("Leather Wallet (Demo)", 990, 80, 1, None),
        ("Sunglasses (Demo)", 790, 45, 1, None),
        ("Hoodie (Demo)", 1450, 40, 1, Some("products/demo-hoodie.jpg")),
        ("Smart Watch (Demo)", 3990, 42, 2, None),
        ("Wireless Earbuds (Demo)", 1890, 60, 2, None),
        ("Bluetooth Speaker (Demo)", 2490, 25, 2, Some("products/demo-speaker.jpg")),
        ("Power Bank (Demo)", 1290, 70, 2, None),
        ("Backpack (Demo)", 1590, 35, 3, None),
        ("Tote Bag (Demo)", 850, 55, 3, None),
        ("Travel Mug (Demo)", 550, 90, 4, None),
        ("Desk Lamp (Demo)", 1150, 28, 4, Some("products/demo-desk-lamp.jpg")),
        ("Water Bottle (Demo)", 450, 150, 4, None),
    ];

    for (name, price, stock, category, image) in products {
        let category_id = Some(category_ids[category]);
        match image {
            // ছবি থাকলে image_path-সহ update; না থাকলে image_path ছোঁয়া হয় না,
            // যাতে admin-এর upload করা ছবি seeder আবার চালালে মুছে না যায়।
            Some(path) => {
                Product::update_or_create(
                    Product::name.eq(name),
                    create!(Product {
                        price,
                        stock,
                        category_id,
                        image_path: Some(path.to_string()),
                        ..
                    }),
                )
                .await?;
            }
            None => {
                Product::update_or_create(
                    Product::name.eq(name),
                    create!(Product {
                        price,
                        stock,
                        category_id,
                        ..
                    }),
                )
                .await?;
            }
        }
    }

    // Class 25: demo coupon — percent, fixed, মেয়াদ শেষ, বন্ধ — চার অবস্থা।
    // (code, discount_type, discount_value, min_subtotal, max_discount,
    //  is_active, মেয়াদ শেষ কিনা)
    let coupons: [(&str, &str, i64, i64, Option<i64>, bool, bool); 4] = [
        ("DEMO10", "percent", 10, 1000, Some(500), true, false),
        ("FLAT200", "fixed", 200, 2000, None, true, false),
        ("OLD50", "percent", 50, 500, None, true, true),
        ("OFF100", "fixed", 100, 500, None, false, false),
    ];
    for (code, discount_type, discount_value, min_subtotal, max_discount, is_active, expired) in
        coupons
    {
        let expires_at = if expired {
            Some(laravel::now().minus(365.days()).timestamp())
        } else {
            None
        };
        Coupon::update_or_create(
            Coupon::code.eq(code),
            create!(Coupon {
                discount_type: discount_type.to_string(),
                discount_value,
                min_subtotal,
                max_discount,
                is_active,
                expires_at,
                ..
            }),
        )
        .await?;
    }

    Ok(())
}
