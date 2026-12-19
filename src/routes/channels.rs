use laravel::auth::Authenticated;
use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::{Order, User};

// Class 31: private channel-এর অনুমতি — Echo subscribe করার আগে
// POST /broadcasting/auth-এ এখানে যাচাই হয়।
// orders.{order}: শুধু order-এর মালিক customer অথবা admin।
// users.{user}: শুধু নিজের channel, অন্যেরটা নয়। Guest 403।
pub fn routes(channel: &mut Channels) {
    channel.private("orders.{order}", order_channel);
    channel.private("users.{user}", user_channel);
}

async fn order_channel(order: Order, user: Authenticated<User>) -> bool {
    order.user_id == user.id as i64 || user.is_admin()
}

async fn user_channel(Params(user_id): Params<i64>, user: Authenticated<User>) -> bool {
    user_id == user.id as i64
}
