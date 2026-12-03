## Modify a delivery order

Changes an open order to a LIMIT at 9.12 through the V3 (HFT) endpoint.

```rust
use upstox_client::apis::{order_v3_api, Error};
use upstox_client::models::modify_order_request::{OrderType, Validity};
use upstox_client::models::ModifyOrderRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let body = ModifyOrderRequest {
        quantity: Some(1),
        disclosed_quantity: Some(0),
        ..ModifyOrderRequest::new(Validity::Day, 9.12, "25030310405859".into(), OrderType::Limit, 0.0)
    };

    match order_v3_api::modify_order(&configuration, body, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_v3_api::modify_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_v3_api::modify_order: {e}"),
    }
}
```
