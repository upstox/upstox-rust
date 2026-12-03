## Get IPO order details by order id

Fetches one IPO order.

```rust
use upstox_client::apis::{ipo_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    // The order id comes from ipo_api::apply_for_ipo or ipo_api::get_ipo_orders
    let order_id = "{ipo_order_id}";

    match ipo_api::get_ipo_order_by_id(&configuration, order_id).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling ipo_api::get_ipo_order_by_id: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling ipo_api::get_ipo_order_by_id: {e}"),
    }
}
```

## Read the order and payment status of an IPO order

Prints the status fields and every bid of one IPO order.

```rust
use upstox_client::apis::{ipo_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let order_id = "{ipo_order_id}";

    match ipo_api::get_ipo_order_by_id(&configuration, order_id).await {
        Ok(response) => match response.data {
            Some(order) => {
                println!("symbol:          {}", order.symbol.unwrap_or_default());
                println!("exchange:        {}", order.exchange.unwrap_or_default());
                println!("order status:    {}", order.order_status.unwrap_or_default());
                println!("payment status:  {}", order.payment_status.unwrap_or_default());
                println!("units allotted:  {}", order.units_allotted.unwrap_or(0));
                for bid in order.bids.unwrap_or_default() {
                    println!("   bid: {} @ {:.2} = {:.2}", bid.quantity.unwrap_or(0), bid.price.unwrap_or(0.0), bid.amount.unwrap_or(0.0));
                }
            }
            None => println!("no data returned"),
        },
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling ipo_api::get_ipo_order_by_id: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling ipo_api::get_ipo_order_by_id: {e}"),
    }
}
```

## Look up the most recent IPO order

Reads the latest order id from the order list, then fetches its details.

```rust
use upstox_client::apis::{ipo_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let orders = match ipo_api::get_ipo_orders(&configuration, Some("1"), Some("1")).await {
        Ok(response) => response.data.unwrap_or_default(),
        Err(Error::ResponseError(r)) => return eprintln!("Exception when calling ipo_api::get_ipo_orders: HTTP {} {}", r.status, r.content),
        Err(e) => return eprintln!("Exception when calling ipo_api::get_ipo_orders: {e}"),
    };
    let Some(order_id) = orders.into_iter().next().and_then(|latest| latest.order_id) else {
        return println!("no IPO orders found");
    };

    match ipo_api::get_ipo_order_by_id(&configuration, &order_id).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling ipo_api::get_ipo_order_by_id: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling ipo_api::get_ipo_order_by_id: {e}"),
    }
}
```
