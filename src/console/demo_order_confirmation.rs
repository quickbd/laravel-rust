use laravel::console::{Console, command};

use crate::jobs::SendOrderConfirmation;

/// Class 29 demo: একটা order-এর confirmation job হাতে dispatch করা।
#[command("demo:order-confirmation")]
pub async fn demo_order_confirmation(
    /// Order-এর id।
    order_id: i64,
    console: &mut Console,
) -> laravel::Result<()> {
    let id = SendOrderConfirmation { order_id }.dispatch().await?;
    console.info(format!(
        "SendOrderConfirmation dispatched for order {order_id}: {id}"
    ));
    Ok(())
}
