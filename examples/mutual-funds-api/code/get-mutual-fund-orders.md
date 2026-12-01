## Get all mutual fund orders

Lists your mutual fund orders.

```rust
use upstox_client::apis::{mutual_fund_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match mutual_fund_api::get_mutual_fund_orders(&configuration, None, None, None, None).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling mutual_fund_api::get_mutual_fund_orders: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling mutual_fund_api::get_mutual_fund_orders: {e}"),
    }
}
```

## Get mutual fund orders with filters

Lists only completed BUY orders.

```rust
use upstox_client::apis::{mutual_fund_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match mutual_fund_api::get_mutual_fund_orders(&configuration, Some("COMPLETED"), Some("BUY"), None, None).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling mutual_fund_api::get_mutual_fund_orders: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling mutual_fund_api::get_mutual_fund_orders: {e}"),
    }
}
```

## Get mutual fund orders with pagination

Lists the first page of 10 orders.

```rust
use upstox_client::apis::{mutual_fund_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let page_number = 1;
    let records = 10;

    match mutual_fund_api::get_mutual_fund_orders(&configuration, None, None, Some(page_number), Some(records)).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling mutual_fund_api::get_mutual_fund_orders: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling mutual_fund_api::get_mutual_fund_orders: {e}"),
    }
}
```
