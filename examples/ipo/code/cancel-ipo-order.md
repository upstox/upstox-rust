## Cancel an IPO order

Withdraws an IPO application by its order id.

```rust
use upstox_client::apis::{ipo_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    // The order id comes from ipo_api::apply_for_ipo or ipo_api::get_ipo_orders
    let order_id = "{ipo_order_id}";

    match ipo_api::cancel_ipo_order(&configuration, order_id).await {
        Ok(response) => match response.data {
            Some(data) => {
                println!("cancelled order id: {}", data.order_id.unwrap_or_default());
                println!("status: {}", data.status.unwrap_or_default());
            }
            None => println!("no data returned"),
        },
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling ipo_api::cancel_ipo_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling ipo_api::cancel_ipo_order: {e}"),
    }
}
```

## Apply, then cancel the same IPO order

Applies for an IPO and immediately withdraws that application.

```rust
use upstox_client::apis::{ipo_api, Error};
use upstox_client::models::ipo_apply_request::Category;
use upstox_client::models::{IpoApplyRequest, IpoBidRequest};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let bids = vec![IpoBidRequest::new(10, 150.0)];
    let body = IpoApplyRequest::new("{ipo_slug_id}".into(), "{your_upi_id}".into(), Category::Ind, bids);

    let order_id = match ipo_api::apply_for_ipo(&configuration, body).await {
        Ok(response) => match response.data.and_then(|data| data.order_id) {
            Some(order_id) => order_id,
            None => return println!("no data returned"),
        },
        Err(Error::ResponseError(r)) => return eprintln!("Exception when calling ipo_api::apply_for_ipo: HTTP {} {}", r.status, r.content),
        Err(e) => return eprintln!("Exception when calling ipo_api::apply_for_ipo: {e}"),
    };
    println!("applied, order id: {order_id}");

    match ipo_api::cancel_ipo_order(&configuration, &order_id).await {
        Ok(response) => {
            if let Some(status) = response.data.and_then(|data| data.status) {
                println!("cancelled: {status}");
            }
        }
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling ipo_api::cancel_ipo_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling ipo_api::cancel_ipo_order: {e}"),
    }
}
```

> Note: cancellation is only accepted while the IPO bidding window is still
> open. Once the issue closes, the order can no longer be withdrawn — check
> `bidding_end_date` from `ipo_api::get_ipo_details` before cancelling.
