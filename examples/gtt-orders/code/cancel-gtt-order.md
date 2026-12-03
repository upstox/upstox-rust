## Cancel GTT Order

Cancels a GTT order by its GTT order id.

```rust
use upstox_client::apis::{order_v3_api, Error};
use upstox_client::models::GttCancelOrderRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match order_v3_api::cancel_gtt_order(&configuration, GttCancelOrderRequest::new("GTT-C250303008840".into()), None, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => {
            println!("GTT order canceled:");
            println!("{}", serde_json::to_string_pretty(&response).unwrap());
        }
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_v3_api::cancel_gtt_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_v3_api::cancel_gtt_order: {e}"),
    }
}
```
