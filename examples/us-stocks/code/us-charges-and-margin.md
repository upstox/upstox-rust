## Estimate charges for a market order

Charge estimate for buying 1 AAPL share at market.

```rust
use upstox_client::apis::{us_stocks_order_api, Error};
use upstox_client::models::us_order_estimate_request::{OrderType, TransactionType};
use upstox_client::models::UsOrderEstimateRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    // Nothing is placed
    let body = UsOrderEstimateRequest::new(1.0, "US_EQ|AAPL".to_owned(), TransactionType::Buy, OrderType::Market);
    match us_stocks_order_api::estimate_us_order(&configuration, body).await {
        Ok(response) => match response.data {
            Some(data) => {
                println!("total charges: {:.4}", data.total_charges.unwrap_or_default());
                println!("estimated total: {:.4}", data.estimated_total.unwrap_or_default());
            }
            None => println!("no data returned"),
        },
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling us_stocks_order_api::estimate_us_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling us_stocks_order_api::estimate_us_order: {e}"),
    }
}
```

## Estimate charges for a limit order

Charge estimate for selling 0.5 AAPL shares at 150 USD.

```rust
use upstox_client::apis::{us_stocks_order_api, Error};
use upstox_client::models::us_order_estimate_request::{OrderType, TransactionType};
use upstox_client::models::UsOrderEstimateRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    let body = UsOrderEstimateRequest {
        price: Some(150.0),
        ..UsOrderEstimateRequest::new(0.5, "US_EQ|AAPL".to_owned(), TransactionType::Sell, OrderType::Limit)
    };
    match us_stocks_order_api::estimate_us_order(&configuration, body).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling us_stocks_order_api::estimate_us_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling us_stocks_order_api::estimate_us_order: {e}"),
    }
}
```

## Calculate margin for multiple orders

Total margin required for a basket of US orders.

```rust
use upstox_client::apis::{us_stocks_charges_api, Error};
use upstox_client::models::us_order_estimate_request::{OrderType, TransactionType};
use upstox_client::models::{UsMarginRequest, UsOrderEstimateRequest};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    // Up to 20 orders; nothing is placed
    let instruments = vec![
        UsOrderEstimateRequest::new(1.0, "US_EQ|AAPL".to_owned(), TransactionType::Buy, OrderType::Market),
        UsOrderEstimateRequest {
            price: Some(100.0),
            ..UsOrderEstimateRequest::new(2.0, "US_EQ|MSFT".to_owned(), TransactionType::Buy, OrderType::Limit)
        },
    ];
    match us_stocks_charges_api::calculate_us_margin(&configuration, UsMarginRequest::new(instruments)).await {
        Ok(response) => match response.data {
            Some(data) => {
                println!("required margin: {:.2}", data.required_margin.unwrap_or_default());
                println!("sufficient: {} shortfall: {:.2}", data.sufficient.unwrap_or_default(), data.shortfall.unwrap_or_default());
            }
            None => println!("no data returned"),
        },
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling us_stocks_charges_api::calculate_us_margin: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling us_stocks_charges_api::calculate_us_margin: {e}"),
    }
}
```
