## Cancel an open order

Cancels an open order through the V2 endpoint.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let order_id = "231221011081579";

    match order_api::cancel_order(&configuration, order_id, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::cancel_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::cancel_order: {e}"),
    }
}
```
