## Get brokerage details for equity delivery orders

Brokerage and charges for an equity delivery BUY of 10 shares.

```rust
use upstox_client::apis::{charge_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match charge_api::get_brokerage(&configuration, "NSE_EQ|INE669E01016", 10, "D", "BUY", 13.4).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling charge_api::get_brokerage: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling charge_api::get_brokerage: {e}"),
    }
}
```

## Get brokerage details for equity intraday orders

Brokerage and charges for an equity intraday BUY of 10 shares.

```rust
use upstox_client::apis::{charge_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match charge_api::get_brokerage(&configuration, "NSE_EQ|INE669E01016", 10, "I", "BUY", 13.4).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling charge_api::get_brokerage: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling charge_api::get_brokerage: {e}"),
    }
}
```

## Get brokerage details for equity futures and options delivery orders

Brokerage and charges for an F&O delivery BUY of 10 units.

```rust
use upstox_client::apis::{charge_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match charge_api::get_brokerage(&configuration, "NSE_FO|53628", 65, "D", "BUY", 1333.4).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling charge_api::get_brokerage: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling charge_api::get_brokerage: {e}"),
    }
}
```

## Get brokerage details for equity futures and options intraday orders

Brokerage and charges for an F&O intraday BUY of 10 units.

```rust
use upstox_client::apis::{charge_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match charge_api::get_brokerage(&configuration, "NSE_FO|53628", 65, "I", "BUY", 1333.4).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling charge_api::get_brokerage: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling charge_api::get_brokerage: {e}"),
    }
}
```
