## Get trade history for equity segment

Past equity trades between 2025-04-01 and 2026-03-31, first page of 1000.

```rust
use upstox_client::apis::{post_trade_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let page_number = 1;
    let page_size = 1000;

    match post_trade_api::get_trades_by_date_range(&configuration, "2025-04-01", "2026-03-31", page_number, page_size, Some("EQ")).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling post_trade_api::get_trades_by_date_range: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling post_trade_api::get_trades_by_date_range: {e}"),
    }
}
```

## Get trade history for futures and options segment

Past F&O trades between 2025-04-01 and 2026-03-31, first page of 1000.

```rust
use upstox_client::apis::{post_trade_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let page_number = 1;
    let page_size = 1000;

    match post_trade_api::get_trades_by_date_range(&configuration, "2025-04-01", "2026-03-31", page_number, page_size, Some("FO")).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling post_trade_api::get_trades_by_date_range: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling post_trade_api::get_trades_by_date_range: {e}"),
    }
}
```
