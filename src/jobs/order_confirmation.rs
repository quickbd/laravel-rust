use laravel::mail;
use laravel::model::create;
use laravel::queue::{Queueable, job};

use crate::mail::OrderConfirmation;
use crate::models::{AppNotification, Order, User};

// Class 29: order-এর পরের ধীর কাজ queue-তে — customer-কে email,
// customer ও admin-দের app notification। Job শুধু order_id বহন করে,
// চালানোর সময় database থেকে তাজা snapshot পড়ে।
// tries 3 মানে ব্যর্থ হলে মোট তিনবার চেষ্টা, মাঝে 10 সেকেন্ড ও 1 মিনিট বিরতি।
#[derive(Queueable)]
pub struct SendOrderConfirmation {
    pub order_id: i64,
}

#[job(name = "orders.confirmation", tries = 3, backoff = [10.seconds(), 1.minutes()])]
impl SendOrderConfirmation {
    async fn handle(self) -> laravel::Result<()> {
        // একই order-এর notification আগে হয়ে থাকলে আবার পাঠানো নয় —
        // retry-তে duplicate email আটকানোর সহজ পাহারা (idempotent ভাবনা)।
        let done = AppNotification::query()
            .filter(
                AppNotification::kind.eq("order_confirmation")
                    & AppNotification::url.eq(format!("/my-orders/{}", self.order_id)),
            )
            .count()
            .await?;
        if done > 0 {
            return Ok(());
        }

        let mut order = Order::find_or_fail(self.order_id).await?;
        order.load(Order::items).await?;
        let customer = User::query()
            .filter(User::id.eq(order.user_id as u64))
            .first()
            .await?;

        let items_text = order
            .items
            .iter()
            .map(|item| {
                format!(
                    "{} x{} = {} টাকা",
                    item.product_name,
                    item.quantity,
                    item.price * item.quantity
                )
            })
            .collect::<Vec<_>>()
            .join(", ");

        // Email: MAIL_MAILER=log হলে আসল email যায় না, log-এ লেখা হয়।
        if let Some(customer) = &customer {
            mail::to(customer.email.as_str())
                .send(OrderConfirmation {
                    customer_name: order.customer_name.clone(),
                    order_id: order.id,
                    items_text: items_text.clone(),
                    subtotal: order.subtotal,
                    discount: order.discount,
                    delivery_charge: order.delivery_charge,
                    total: order.total,
                })
                .await?;
        }

        // Customer-এর নিজের notification।
        create!(AppNotification {
            user_id: order.user_id,
            kind: "order_confirmation".to_string(),
            title: format!("Order #{} নিশ্চিত হয়েছে", order.id),
            body: format!(
                "{} — মোট {} টাকা (COD)। অবস্থা: {}।",
                items_text, order.total, order.status
            ),
            url: Some(format!("/my-orders/{}", order.id)),
        })
        .await?;

        // সব admin-এর জন্য নতুন order-এর খবর।
        let admins = User::query().filter(User::role.eq("admin")).get().await?;
        for admin in admins {
            create!(AppNotification {
                user_id: admin.id as i64,
                kind: "new_order".to_string(),
                title: format!("নতুন order #{}", order.id),
                body: format!(
                    "{} — মোট {} টাকা (COD), status {}।",
                    order.customer_name, order.total, order.status
                ),
                url: Some(format!("/admin/orders/{}", order.id)),
            })
            .await?;
        }
        Ok(())
    }
}
