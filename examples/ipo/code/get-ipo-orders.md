## Get IPO orders

Lists your IPO applications.

```rust
use upstox_client::apis::{ipo_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match ipo_api::get_ipo_orders(&configuration, None, None).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling ipo_api::get_ipo_orders: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling ipo_api::get_ipo_orders: {e}"),
    }
}
```

## Get IPO orders with pagination

Lists the first page of 20 IPO applications and prints the page metadata.

```rust
use upstox_client::apis::{ipo_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    match ipo_api::get_ipo_orders(&configuration, Some("1"), Some("20")).await {
        Ok(response) => {
            println!("{}", serde_json::to_string_pretty(&response).unwrap());
            if let Some(page) = response.meta_data.and_then(|meta| meta.page) {
                println!("page: {} of {}, {} records of {}", page.page_number.unwrap_or(0), page.total_pages.unwrap_or(0),
                         page.records.unwrap_or(0), page.total_records.unwrap_or(0));
            }
        }
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling ipo_api::get_ipo_orders: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling ipo_api::get_ipo_orders: {e}"),
    }
}
```

## Iterate over IPO orders and their bids

Prints each IPO order with its bids.

```rust
use upstox_client::apis::{ipo_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    match ipo_api::get_ipo_orders(&configuration, Some("1"), Some("30")).await {
        Ok(response) => {
            for order in response.data.unwrap_or_default() {
                println!("{} {} {} {}", order.order_id.unwrap_or_default(), order.symbol.unwrap_or_default(),
                         order.order_status.unwrap_or_default(), order.payment_status.unwrap_or_default());
            for bid in order.bids.unwrap_or_default() {
                println!("   bid: {} @ {:.2} = {:.2}", bid.quantity.unwrap_or(0), bid.price.unwrap_or(0.0), bid.amount.unwrap_or(0.0));
            }
            }
        }
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling ipo_api::get_ipo_orders: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling ipo_api::get_ipo_orders: {e}"),
    }
}
```
