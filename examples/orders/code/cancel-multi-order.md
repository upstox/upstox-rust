## Cancel all the open orders

Cancels every open order.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    // Arguments: tag, segment, algo name (None to omit)

    match order_api::cancel_multi_order(&configuration, None, None, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::cancel_multi_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::cancel_multi_order: {e}"),
    }
}
```

## Cancel all the open orders for a given segment

Cancels open orders in the NSE_FO segment only.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match order_api::cancel_multi_order(&configuration, None, Some("NSE_FO"), None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::cancel_multi_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::cancel_multi_order: {e}"),
    }
}
```

## Cancel all the open orders for a given tag

Cancels open orders placed with tag `xyz`.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match order_api::cancel_multi_order(&configuration, Some("xyz"), None, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::cancel_multi_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::cancel_multi_order: {e}"),
    }
}
```
