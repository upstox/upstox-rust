## Cancel an open order

Cancels an open US stock order.

```rust
use upstox_client::apis::{us_stocks_order_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match us_stocks_order_api::cancel_us_order(&configuration, "{us_order_id}").await {
        Ok(response) => match response.data {
            Some(data) => println!("cancelled order id: {}", data.order_id.unwrap_or_default()),
            None => println!("no data returned"),
        },
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling us_stocks_order_api::cancel_us_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling us_stocks_order_api::cancel_us_order: {e}"),
    }
}
```
