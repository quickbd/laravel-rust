# DemoShop — Laravel Rust E-commerce (Demo Project)

> **Demo project for learning.** All products, users, orders and prices are
> invented demo data. No real shop, no real payment, no real customer data.
> Built with **laravel-rust 0.3.0 (beta)** — APIs may change before 1.0.

A complete small e-commerce shop built step by step in the
**Laravel Rust Bangla Course (Beginner to Advanced)** by
মো: হাসানাত জামিল • Laravel Expert.

## Features

- Shop page with search, category filter, price range, sort, pagination
- Product details with related products and live stock status
- Session cart (price always read fresh from the database)
- Checkout with coupon, delivery charge rules, Cash on Delivery,
  order snapshot and stock decrement inside one transaction
- Customer order history with Bengali status timeline
- Admin: product/category CRUD with image upload, order status flow
  (pending → confirmed → shipped → delivered, cancel returns stock),
  sales statistics
- Authentication, roles (customer/admin), middleware, policies
- REST API `/api/v1` with bearer tokens and abilities (read / admin),
  Postman collection included in the course files
- Queue jobs: order confirmation mail (log driver in demo) and
  app notifications for customer and admin
- Scheduler: daily maintenance (expired coupons/tokens, low-stock alert)
- Cache with invalidation, login rate limit (429), security headers
- Real-time order status via Reverb WebSocket + Echo (private channels)
- 13 automated tests (unit + feature), database indexes,
  honest local benchmark notes in the course

## Tech stack

- Laravel Rust 0.3.0 (beta), Axum + Tokio, Rust
- Inertia + React + TypeScript + Tailwind CSS
- SQLite for learning (PostgreSQL feature available for production)
- Reverb WebSocket broadcasting

## Run locally

```bash
laravel new demoshop --rust   # or clone your copy
cd demoshop
cp .env.example .env          # then set your own APP_KEY
laravel migrate
laravel db:seed demo_shop     # demo data only
laravel serve                 # app
laravel queue:work            # queue worker (separate terminal)
laravel reverb:start          # WebSocket server (separate terminal)
```

## Tests

```bash
cargo test                    # 13 tests, separate test database
```

## Screenshots

Add your own screenshots here before publishing. Use demo data only —
never publish real customer names, phone numbers, or secrets.
Label demo screens as demo.

## Security notes

- `.env` is git-ignored — never commit secrets, keys or passwords.
- Production: `APP_DEBUG=false`, fresh `APP_KEY`, HTTPS,
  real mail provider, off-server tested backups.
- Demo accounts only; change every demo password before any real use.

## License

Learning project. Laravel Rust itself is beta software — check the
official docs for the current version before production use.
