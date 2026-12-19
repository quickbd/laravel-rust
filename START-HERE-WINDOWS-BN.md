# DemoShop — Full Source Code (Laravel Rust)

এই folder-টাই পুরো DemoShop e-commerce app-এর source code
(Laravel Rust course, Class 01–36-এর final project)।
Zip-টা `D:\` drive-এ extract করলেই হবে: `D:\rust\`

## যা আছে
- `src/` — Rust backend (handlers, models, routes, jobs, events)
- `resources/js/` — React + TypeScript + Tailwind frontend
- `database/` — সব migration + demo seeder
- `tests/` — 13টা test (unit + feature)
- `public/build/` — তৈরি frontend asset
- `course-extras/` — Postman collection, class code snippet, portfolio README

## যা নেই (ইচ্ছা করে বাদ)
- `.env` (secret থাকে — নিজেরটা বানাতে হবে, নিচে দেখুন)
- `target/` আর `node_modules/` (build করলেই তৈরি হবে, কয়েক GB)
- database file (demo data seeder দিয়ে আবার তৈরি হবে)

## Windows-এ চালানো
আগে লাগবে: Rust 1.99+, Node.js LTS, Git, Laravel CLI
(course-এর Class 02-তে setup দেখানো আছে)।

```powershell
cd D:\rust
copy .env.example .env
# .env খুলে APP_KEY, REVERB_APP_KEY, REVERB_APP_SECRET-এ নিজের মান বসান
# APP_KEY বানাতে: laravel key:generate (বা cargo run -- key:generate)
npm install
npm run build
laravel migrate
laravel db:seed demo_shop
laravel serve
```
আলাদা terminal-এ queue আর real-time-এর জন্য:
```powershell
laravel queue:work
laravel reverb:start
```
তারপর browser-এ: http://localhost:8000/shop

## Admin বানানো
Seeder user বানায় না। আগে site-এ register করুন, তারপর
sqlite3 দিয়ে নিজের account-কে admin করুন:
```powershell
sqlite3 storage\app\database.sqlite "update users set role='admin' where email='your@email.com';"
```

## Test
```powershell
cargo test
```

## সতর্কতা
- Demo project: সব product/order/টাকা নমুনা data, payment শুধু COD,
  email log driver-এ (আসল email যায় না)।
- Laravel Rust beta (0.3.0 দিয়ে বানানো) — 1.0-এর আগে breaking
  change আসতে পারে। আসল server-এ তোলার আগে course-এর
  Class 34–35 (deployment + checklist) দেখুন।
- `.env` কখনো GitHub-এ তুলবেন না।
