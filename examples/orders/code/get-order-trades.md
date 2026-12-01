## Get trades for an order number

Trades executed against one order.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let order_id = "{your_order_id}";

    match order_api::get_trades_by_order(&configuration, order_id).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::get_trades_by_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::get_trades_by_order: {e}"),
    }
}
```
