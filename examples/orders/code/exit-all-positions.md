## Exit all the open positions

Squares off every open position.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    // Arguments: tag, segment, algo name (None to omit)

    match order_api::exit_positions(&configuration, None, None, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::exit_positions: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::exit_positions: {e}"),
    }
}
```

## Exit all the open positions for a given segment

Squares off positions in the NSE_FO segment only.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match order_api::exit_positions(&configuration, None, Some("NSE_FO"), None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::exit_positions: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::exit_positions: {e}"),
    }
}
```

## Exit all the open positions for a given tag

Squares off positions opened with tag `xyz`.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match order_api::exit_positions(&configuration, Some("xyz"), None, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::exit_positions: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::exit_positions: {e}"),
    }
}
```
