## Cancel an open order

Cancels an open order through the V3 (HFT) endpoint.

```rust
use upstox_client::apis::{order_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match order_v3_api::cancel_order(&configuration, "2501211050101", None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_v3_api::cancel_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_v3_api::cancel_order: {e}"),
    }
}
```
