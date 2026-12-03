## Get US order book

Lists today's US orders in every state.

```rust
use upstox_client::apis::{us_stocks_order_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    // Today's orders in every state
    match us_stocks_order_api::get_us_order_book(&configuration, None).await {
        Ok(response) => {
            for order in response.data.unwrap_or_default() {
                let status = order.status.map(|s| format!("{s:?}")).unwrap_or_default();
                println!("{} {} {} {}", order.order_id.unwrap_or_default(), order.trading_symbol.unwrap_or_default(), status, order.filled_quantity.unwrap_or_default());
            }
        }
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling us_stocks_order_api::get_us_order_book: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling us_stocks_order_api::get_us_order_book: {e}"),
    }
}
```

## Get US order book filtered by tag

Lists today's US orders placed with a given tag.

```rust
use upstox_client::apis::{us_stocks_order_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    // Exact, case-sensitive match on the tag set when placing the order
    match us_stocks_order_api::get_us_order_book(&configuration, Some("my-us-order")).await {
        Ok(response) => {
            for order in response.data.unwrap_or_default() {
                let status = order.status.map(|s| format!("{s:?}")).unwrap_or_default();
                println!("{} {} {}", order.order_id.unwrap_or_default(), order.tag.unwrap_or_default(), status);
            }
        }
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling us_stocks_order_api::get_us_order_book: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling us_stocks_order_api::get_us_order_book: {e}"),
    }
}
```

## Get US order details by order id

Fetches the status of one US order.

```rust
use upstox_client::apis::{us_stocks_order_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match us_stocks_order_api::get_us_order_details(&configuration, "{us_order_id}").await {
        Ok(response) => match response.data {
            Some(order) => println!("{} {}", order.status.map(|s| format!("{s:?}")).unwrap_or_default(), order.status_message.unwrap_or_default()),
            None => println!("no data returned"),
        },
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling us_stocks_order_api::get_us_order_details: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling us_stocks_order_api::get_us_order_details: {e}"),
    }
}
```
