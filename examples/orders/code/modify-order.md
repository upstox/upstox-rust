## Modify a delivery order

Changes an open order to a MARKET order for 2 units through the V2 endpoint.

```rust
use upstox_client::apis::{order_api, Error};
use upstox_client::models::modify_order_request::{OrderType, Validity};
use upstox_client::models::ModifyOrderRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let body = ModifyOrderRequest {
        quantity: Some(2),
        disclosed_quantity: Some(0),
        ..ModifyOrderRequest::new(Validity::Day, 0.0, "231222010275930".into(), OrderType::Market, 0.0)
    };

    match order_api::modify_order(&configuration, body, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_api::modify_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_api::modify_order: {e}"),
    }
}
```
