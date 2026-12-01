## Get equity and commodity funds

Funds and margin for both segments.

```rust
use upstox_client::apis::{user_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match user_api::get_user_fund_margin(&configuration, None).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling user_api::get_user_fund_margin: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling user_api::get_user_fund_margin: {e}"),
    }
}
```

## Get equity funds

Funds and margin for the securities (SEC) segment.

```rust
use upstox_client::apis::{user_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match user_api::get_user_fund_margin(&configuration, Some("SEC")).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling user_api::get_user_fund_margin: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling user_api::get_user_fund_margin: {e}"),
    }
}
```

## Get commodity funds

Funds and margin for the commodity (COM) segment.

```rust
use upstox_client::apis::{user_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match user_api::get_user_fund_margin(&configuration, Some("COM")).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling user_api::get_user_fund_margin: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling user_api::get_user_fund_margin: {e}"),
    }
}
```
