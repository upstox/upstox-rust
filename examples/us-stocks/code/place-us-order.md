## Place a market order by quantity

Buys 1.5 shares of AAPL at market.

```rust
use upstox_client::apis::{us_stocks_order_api, Error};
use upstox_client::models::us_place_order_request::{OrderType, TransactionType, Validity};
use upstox_client::models::UsPlaceOrderRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    // Fractional quantities are allowed only on fractionable stocks
    let body = UsPlaceOrderRequest {
        quantity: Some(1.5),
        ..UsPlaceOrderRequest::new(Validity::Day, "US_EQ|AAPL".to_owned(), TransactionType::Buy, OrderType::Market)
    };
    match us_stocks_order_api::place_us_order(&configuration, body).await {
        Ok(response) => match response.data {
            Some(data) => println!("order id: {}", data.order_id.unwrap_or_default()),
            None => println!("no data returned"),
        },
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling us_stocks_order_api::place_us_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling us_stocks_order_api::place_us_order: {e}"),
    }
}
```

## Place a market order by USD amount

Buys 50 USD worth of AAPL at market.

```rust
use upstox_client::apis::{us_stocks_order_api, Error};
use upstox_client::models::us_place_order_request::{OrderType, TransactionType, Validity};
use upstox_client::models::UsPlaceOrderRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    // Size the order by USD amount instead of quantity
    let body = UsPlaceOrderRequest {
        amount: Some(50.0),
        ..UsPlaceOrderRequest::new(Validity::Day, "US_EQ|AAPL".to_owned(), TransactionType::Buy, OrderType::Market)
    };
    match us_stocks_order_api::place_us_order(&configuration, body).await {
        Ok(response) => match response.data {
            Some(data) => println!("order id: {}", data.order_id.unwrap_or_default()),
            None => println!("no data returned"),
        },
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling us_stocks_order_api::place_us_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling us_stocks_order_api::place_us_order: {e}"),
    }
}
```

## Place a limit order

Buys 2 shares of AAPL with a limit price of 150.25 USD.

```rust
use upstox_client::apis::{us_stocks_order_api, Error};
use upstox_client::models::us_place_order_request::{OrderType, TransactionType, Validity};
use upstox_client::models::UsPlaceOrderRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    let body = UsPlaceOrderRequest {
        quantity: Some(2.0),
        price: Some(150.25),
        tag: Some("my-us-order".to_owned()),
        ..UsPlaceOrderRequest::new(Validity::Day, "US_EQ|AAPL".to_owned(), TransactionType::Buy, OrderType::Limit)
    };
    match us_stocks_order_api::place_us_order(&configuration, body).await {
        Ok(response) => match response.data {
            Some(data) => println!("order id: {}", data.order_id.unwrap_or_default()),
            None => println!("no data returned"),
        },
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling us_stocks_order_api::place_us_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling us_stocks_order_api::place_us_order: {e}"),
    }
}
```
