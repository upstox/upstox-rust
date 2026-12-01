## Place an order with slicing enabled

A large F&O market order that the V3 endpoint slices into freeze-limit chunks.

```rust
use upstox_client::apis::{order_v3_api, Error};
use upstox_client::models::place_order_v3_request::{OrderType, Product, TransactionType, Validity};
use upstox_client::models::PlaceOrderV3Request;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let body = PlaceOrderV3Request {
        tag: Some("string".into()),
        slice: Some(true),
        ..PlaceOrderV3Request::new(3900, Product::D, Validity::Day, 0.0, "NSE_FO|53628".into(), OrderType::Market, TransactionType::Buy, 0, 0.0, false)
    };

    match order_v3_api::place_order(&configuration, body, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_v3_api::place_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_v3_api::place_order: {e}"),
    }
}
```

## Place an order with slicing disabled

An F&O market order placed as a single order.

```rust
use upstox_client::apis::{order_v3_api, Error};
use upstox_client::models::place_order_v3_request::{OrderType, Product, TransactionType, Validity};
use upstox_client::models::PlaceOrderV3Request;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let body = PlaceOrderV3Request {
        tag: Some("string".into()),
        slice: Some(false),
        ..PlaceOrderV3Request::new(65, Product::D, Validity::Day, 0.0, "NSE_FO|53628".into(), OrderType::Market, TransactionType::Buy, 0, 0.0, false)
    };

    match order_v3_api::place_order(&configuration, body, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_v3_api::place_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_v3_api::place_order: {e}"),
    }
}
```
