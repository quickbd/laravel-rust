use laravel::mail::Mailable;

// Class 29: order নিশ্চিত হওয়ার email।
// Field-গুলো সরাসরি view-তে যায়: resources/views/mail/order-confirmation.html
// MAIL_MAILER=log থাকলে আসল email যায় না — পুরো email log-এ লেখা হয়।
#[derive(Mailable)]
#[mail(subject = "Your DemoShop order #{order_id} is confirmed")]
pub struct OrderConfirmation {
    pub customer_name: String,
    pub order_id: i64,
    pub items_text: String,
    pub subtotal: i64,
    pub discount: i64,
    pub delivery_charge: i64,
    pub total: i64,
}
