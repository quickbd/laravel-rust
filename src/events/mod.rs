mod order_status;

pub use order_status::OrderStatusChanged;

use laravel::event::Event;

#[derive(Event)]
pub struct ExampleEvent {
    pub id: u64,
}
