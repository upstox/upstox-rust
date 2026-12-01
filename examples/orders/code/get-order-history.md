## Get order history for an order number

Every state transition of one order.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let order_id = "240112010371054";

    match order_api::get_order_details(&configuration, Some(order_id), None).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::get_order_details: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::get_order_details: {e}"),
    }
}
```
