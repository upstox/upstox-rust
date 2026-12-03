## Get order details for an order number

Latest state of one order.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match order_api::get_order_status(&configuration, Some("2410170106208487")).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::get_order_status: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::get_order_status: {e}"),
    }
}
```
