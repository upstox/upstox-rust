## Place a multi order

Places a single order through the multi-order endpoint.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::models::multi_order_request::{OrderType, Product, TransactionType, Validity};
use upstox_client::models::MultiOrderRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let orders = vec![
        MultiOrderRequest {
            tag: Some("string".into()),
            ..MultiOrderRequest::new(65, Product::D, Validity::Day, 0.0, false, "NSE_FO|53628".into(), OrderType::Market, TransactionType::Buy, 0, 0.0, true, "1".into())
        },
    ];

    match order_api::place_multi_order(&configuration, orders, None, None).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::place_multi_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::place_multi_order: {e}"),
    }
}
```

## Place Multiple BUY and SELL Orders

Places a BUY and a SELL leg in one request; each leg needs a unique correlation id.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::models::multi_order_request::{OrderType, Product, TransactionType, Validity};
use upstox_client::models::MultiOrderRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let orders = vec![
        MultiOrderRequest {
            tag: Some("string".into()),
            ..MultiOrderRequest::new(65, Product::D, Validity::Day, 0.0, false, "NSE_FO|53628".into(), OrderType::Market, TransactionType::Buy, 0, 0.0, true, "1".into())
        },
        MultiOrderRequest {
            tag: Some("string".into()),
            ..MultiOrderRequest::new(65, Product::D, Validity::Day, 0.0, false, "NSE_FO|53630".into(), OrderType::Market, TransactionType::Sell, 0, 0.0, true, "2".into())
        },
    ];

    match order_api::place_multi_order(&configuration, orders, None, None).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::place_multi_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::place_multi_order: {e}"),
    }
}
```

## Place Multiple Orders with Auto Slicing enabled

Lets the exchange freeze-quantity limit split the order automatically.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::models::multi_order_request::{OrderType, Product, TransactionType, Validity};
use upstox_client::models::MultiOrderRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let orders = vec![
        MultiOrderRequest {
            tag: Some("string".into()),
            ..MultiOrderRequest::new(3900, Product::D, Validity::Day, 0.0, true, "NSE_FO|53628".into(), OrderType::Market, TransactionType::Buy, 0, 0.0, true, "1".into())
        },
    ];

    match order_api::place_multi_order(&configuration, orders, None, None).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::place_multi_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::place_multi_order: {e}"),
    }
}
```
