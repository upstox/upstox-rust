## Place a delivery market order

Delivery BUY at market price.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::models::place_order_request::{OrderType, Product, TransactionType, Validity};
use upstox_client::models::PlaceOrderRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let body = PlaceOrderRequest {
        tag: Some("string".into()),
        ..PlaceOrderRequest::new(1, Product::D, Validity::Day, 0.0, "NSE_EQ|INE528G01035".into(), OrderType::Market, TransactionType::Buy, 0, 0.0, false)
    };

    match order_api::place_order(&configuration, body, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::place_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::place_order: {e}"),
    }
}
```

## Place a delivery limit order

Delivery BUY with a limit price of 20.0.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::models::place_order_request::{OrderType, Product, TransactionType, Validity};
use upstox_client::models::PlaceOrderRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let body = PlaceOrderRequest {
        tag: Some("string".into()),
        ..PlaceOrderRequest::new(1, Product::D, Validity::Day, 20.0, "NSE_EQ|INE528G01035".into(), OrderType::Limit, TransactionType::Buy, 0, 20.1, false)
    };

    match order_api::place_order(&configuration, body, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::place_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::place_order: {e}"),
    }
}
```

## Place a delivery stop-loss order

Delivery stop-loss limit BUY triggered at 19.5.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::models::place_order_request::{OrderType, Product, TransactionType, Validity};
use upstox_client::models::PlaceOrderRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let body = PlaceOrderRequest {
        tag: Some("string".into()),
        ..PlaceOrderRequest::new(1, Product::D, Validity::Day, 20.0, "NSE_EQ|INE528G01035".into(), OrderType::Sl, TransactionType::Buy, 0, 19.5, false)
    };

    match order_api::place_order(&configuration, body, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::place_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::place_order: {e}"),
    }
}
```

## Place a delivery stop-loss order market

Delivery stop-loss market BUY triggered at 21.5.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::models::place_order_request::{OrderType, Product, TransactionType, Validity};
use upstox_client::models::PlaceOrderRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let body = PlaceOrderRequest {
        tag: Some("string".into()),
        ..PlaceOrderRequest::new(1, Product::D, Validity::Day, 0.0, "NSE_EQ|INE528G01035".into(), OrderType::SlM, TransactionType::Buy, 0, 21.5, false)
    };

    match order_api::place_order(&configuration, body, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::place_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::place_order: {e}"),
    }
}
```

## Place an intraday market order

Intraday BUY at market price.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::models::place_order_request::{OrderType, Product, TransactionType, Validity};
use upstox_client::models::PlaceOrderRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let body = PlaceOrderRequest {
        tag: Some("string".into()),
        ..PlaceOrderRequest::new(1, Product::I, Validity::Day, 0.0, "NSE_EQ|INE528G01035".into(), OrderType::Market, TransactionType::Buy, 0, 0.0, false)
    };

    match order_api::place_order(&configuration, body, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::place_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::place_order: {e}"),
    }
}
```

## Place an intraday limit order

Intraday BUY with a limit price of 20.0.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::models::place_order_request::{OrderType, Product, TransactionType, Validity};
use upstox_client::models::PlaceOrderRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let body = PlaceOrderRequest {
        tag: Some("string".into()),
        ..PlaceOrderRequest::new(1, Product::I, Validity::Day, 20.0, "NSE_EQ|INE528G01035".into(), OrderType::Limit, TransactionType::Buy, 0, 20.1, false)
    };

    match order_api::place_order(&configuration, body, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::place_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::place_order: {e}"),
    }
}
```

## Place an intraday stop-loss order

Intraday stop-loss limit BUY triggered at 19.5.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::models::place_order_request::{OrderType, Product, TransactionType, Validity};
use upstox_client::models::PlaceOrderRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let body = PlaceOrderRequest {
        tag: Some("string".into()),
        ..PlaceOrderRequest::new(1, Product::I, Validity::Day, 20.0, "NSE_EQ|INE528G01035".into(), OrderType::Sl, TransactionType::Buy, 0, 19.5, false)
    };

    match order_api::place_order(&configuration, body, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::place_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::place_order: {e}"),
    }
}
```

## Place an intraday stop-loss market order

Intraday stop-loss market BUY triggered at 21.5.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::models::place_order_request::{OrderType, Product, TransactionType, Validity};
use upstox_client::models::PlaceOrderRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let body = PlaceOrderRequest {
        tag: Some("string".into()),
        ..PlaceOrderRequest::new(1, Product::I, Validity::Day, 0.0, "NSE_EQ|INE528G01035".into(), OrderType::SlM, TransactionType::Buy, 0, 21.5, false)
    };

    match order_api::place_order(&configuration, body, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::place_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::place_order: {e}"),
    }
}
```

## Place a delivery market amo (after market order)

Delivery market BUY queued as an after-market order.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::models::place_order_request::{OrderType, Product, TransactionType, Validity};
use upstox_client::models::PlaceOrderRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let body = PlaceOrderRequest {
        tag: Some("string".into()),
        ..PlaceOrderRequest::new(1, Product::D, Validity::Day, 0.0, "NSE_EQ|INE528G01035".into(), OrderType::Market, TransactionType::Buy, 0, 0.0, true)
    };

    match order_api::place_order(&configuration, body, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::place_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::place_order: {e}"),
    }
}
```
