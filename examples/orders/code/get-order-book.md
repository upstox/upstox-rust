## Get all orders for the day

Lists every order placed today.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match order_api::get_order_book(&configuration).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::get_order_book: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::get_order_book: {e}"),
    }
}
```
