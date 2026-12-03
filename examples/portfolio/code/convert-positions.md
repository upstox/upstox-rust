## Convert a position from intraday to delivery

Converts 1 unit of an intraday position to delivery.

```rust
use upstox_client::apis::{portfolio_api, Error};
use upstox_client::models::convert_position_request::{NewProduct, OldProduct, TransactionType};
use upstox_client::models::ConvertPositionRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let body = ConvertPositionRequest::new("NSE_EQ|INE528G01035".into(), NewProduct::D, OldProduct::I, TransactionType::Buy, 1);

    match portfolio_api::convert_positions(&configuration, body).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling portfolio_api::convert_positions: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling portfolio_api::convert_positions: {e}"),
    }
}
```

## Convert a position from delivery to intraday

Converts 1 unit of a delivery position to intraday.

```rust
use upstox_client::apis::{portfolio_api, Error};
use upstox_client::models::convert_position_request::{NewProduct, OldProduct, TransactionType};
use upstox_client::models::ConvertPositionRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let body = ConvertPositionRequest::new("NSE_EQ|INE528G01035".into(), NewProduct::I, OldProduct::D, TransactionType::Buy, 1);

    match portfolio_api::convert_positions(&configuration, body).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling portfolio_api::convert_positions: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling portfolio_api::convert_positions: {e}"),
    }
}
```
