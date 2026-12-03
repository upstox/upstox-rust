## Apply for an IPO

Submits a single-bid IPO application paid through a UPI mandate.

```rust
use upstox_client::apis::{ipo_api, Error};
use upstox_client::models::ipo_apply_request::Category;
use upstox_client::models::{IpoApplyRequest, IpoBidRequest};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    // id is the IPO slug id returned by ipo_api::get_ipo_listing; category is Ind or Hni; 1 to 3 bids
    let bids = vec![IpoBidRequest::new(10, 150.0)];
    let body = IpoApplyRequest::new("{ipo_slug_id}".into(), "{your_upi_id}".into(), Category::Ind, bids);

    match ipo_api::apply_for_ipo(&configuration, body).await {
        Ok(response) => match response.data {
            Some(data) => println!("IPO order id: {}", data.order_id.unwrap_or_default()),
            None => println!("no data returned"),
        },
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling ipo_api::apply_for_ipo: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling ipo_api::apply_for_ipo: {e}"),
    }
}
```

## Apply for an IPO with multiple bids

Submits an HNI application with three bids at different prices.

```rust
use upstox_client::apis::{ipo_api, Error};
use upstox_client::models::ipo_apply_request::Category;
use upstox_client::models::{IpoApplyRequest, IpoBidRequest};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    // Build valid bids from the cut-off price and lot size in ipo_api::get_ipo_details
    let bids = [(10, 150.0), (20, 155.0), (30, 160.0)]
        .into_iter()
        .map(|(quantity, price)| IpoBidRequest::new(quantity, price))
        .collect();
    let body = IpoApplyRequest::new("{ipo_slug_id}".into(), "{your_upi_id}".into(), Category::Hni, bids);

    match ipo_api::apply_for_ipo(&configuration, body).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling ipo_api::apply_for_ipo: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling ipo_api::apply_for_ipo: {e}"),
    }
}
```

> Note: after a successful application, approve the UPI mandate request in your
> UPI app to block the funds. Until the mandate is approved, the order remains
> pending.
