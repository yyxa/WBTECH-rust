use axum::{
    routing::get,
    response::Json,
    Router,
};
use serde_json::{json, Value};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio_postgres::{NoTls, Error};
use dotenv::dotenv;
use std::env;
use once_cell::sync::Lazy;

static CONNECTION_STRING: Lazy<String> = Lazy::new(|| {
    dotenv().ok();

    let user = env::var("POSTGRES_USER").expect("POSTGRES_USER must be set");
    let password = env::var("POSTGRES_PASSWORD").expect("POSTGRES_PASSWORD must be set");
    let db = env::var("POSTGRES_DB").expect("POSTGRES_DB must be set");
    let host = env::var("POSTGRES_HOST").expect("POSTGRES_HOST must be set");
    let port = env::var("POSTGRES_PORT").expect("POSTGRES_PORT must be set");

    format!(
        "host={} user={} password={} dbname={} port={}",
        host, user, password, db, port
    )
});

#[derive(Serialize, Deserialize, Debug)]
struct Delivery {
    name: String,
    phone: String,
    zip: String,
    city: String,
    address: String,
    region: String,
    email: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct Payment {
    transaction: String,
    request_id: String,
    currency: String,
    provider: String,
    amount: i64,
    payment_dt: i64,
    bank: String,
    delivery_cost: i64,
    goods_total: i64,
    custom_fee: i64,
}

#[derive(Serialize, Deserialize, Debug)]
struct Item {
    chrt_id: i64,
    track_number: String,
    price: i64,
    rid: String,
    name: String,
    sale: i64,
    size: String,
    total_price: i64,
    nm_id: i64,
    brand: String,
    status: i64,
}

#[derive(Serialize, Deserialize, Debug)]
struct Order {
    order_uid: String,
    track_number: String,
    entry: String,
    delivery: Delivery,
    payment: Payment,
    items: Vec<Item>,
    locale: String,
    internal_signature: String,
    customer_id: String,
    delivery_service: String,
    shardkey: String,
    sm_id: i64,
    date_created: String,
    oof_shard: String,
}

async fn make_connection() -> Result<tokio_postgres::Client, Error> {
    let (client, connection) = tokio_postgres::connect(&*CONNECTION_STRING, NoTls).await?;

    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("connection error: {}", e);
        }
    });

    Ok(client)
}

async fn get_order() -> Result<Json<Order>, Error> {
    let client = make_connection().await?;

    let row = client.query_one(
        "SELECT * FROM orders WHERE order_uid=",
        &[]
    ).await.expect("Failed to execute query");

    let order = Order {
        order_uid: row.get(0),
        track_number: row.get(1),
        entry: row.get(2),
        delivery: serde_json::from_value(row.get(3)).expect("Failed to parse delivery"),
        payment: serde_json::from_value(row.get(4)).expect("Failed to parse payment"),
        items: serde_json::from_value(row.get(5)).expect("Failed to parse items"),
        locale: row.get(6),
        internal_signature: row.get(7),
        customer_id: row.get(8),
        delivery_service: row.get(9),
        shardkey: row.get(10),
        sm_id: row.get(11),
        date_created: row.get(12),
        oof_shard: row.get(13),
    };

    Ok(Json(order))
}

async fn add_order() -> Result<Json<Value>, Error> {
    Ok(Json(json!({ "data": 42 })))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/order", get(get_order).post(add_order));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}