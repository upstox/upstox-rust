## Get GTT Order Details

Fetches the details of one GTT order.

```rust
use upstox_client::apis::{order_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match order_v3_api::get_gtt_order_details(&configuration, Some("GTT-C25030300128840")).await {
        Ok(response) => {
            println!("GTT order details:");
            println!("{}", serde_json::to_string_pretty(&response).unwrap());
        }
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_v3_api::get_gtt_order_details: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_v3_api::get_gtt_order_details: {e}"),
    }
}
```
