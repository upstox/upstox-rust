## Get all trades for the day

Lists every trade executed today.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match order_api::get_trade_history(&configuration).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::get_trade_history: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::get_trade_history: {e}"),
    }
}
```
