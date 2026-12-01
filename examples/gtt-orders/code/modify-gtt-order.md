## Modify Single Leg GTT Order

Changes the entry trigger and quantity of a single-leg GTT order.

```rust
use upstox_client::apis::{order_v3_api, Error};
use upstox_client::models::gtt_modify_order_request::Type;
use upstox_client::models::gtt_rule::{Strategy, TriggerType};
use upstox_client::models::{GttModifyOrderRequest, GttRule};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let rules = vec![
        GttRule::new(Strategy::Entry, TriggerType::Above, 7.3),
    ];
    let body = GttModifyOrderRequest::new(Type::Single, 1, rules, "GTT-C25270200137952".into());

    match order_v3_api::modify_gtt_order(&configuration, body, None, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => {
            println!("GTT order response:");
            println!("{}", serde_json::to_string_pretty(&response).unwrap());
        }
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_v3_api::modify_gtt_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_v3_api::modify_gtt_order: {e}"),
    }
}
```

## Modify Multiple Leg GTT Order

Changes the entry, target and stop-loss legs of a multi-leg GTT order.

```rust
use upstox_client::apis::{order_v3_api, Error};
use upstox_client::models::gtt_modify_order_request::Type;
use upstox_client::models::gtt_rule::{Strategy, TriggerType};
use upstox_client::models::{GttModifyOrderRequest, GttRule};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let rules = vec![
        GttRule::new(Strategy::Entry, TriggerType::Above, 7.3),
        GttRule::new(Strategy::Target, TriggerType::Immediate, 7.64),
        GttRule::new(Strategy::Stoploss, TriggerType::Immediate, 7.1),
    ];
    let body = GttModifyOrderRequest::new(Type::Multiple, 1, rules, "GTT-C25280200137522".into());

    match order_v3_api::modify_gtt_order(&configuration, body, None, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => {
            println!("GTT order response:");
            println!("{}", serde_json::to_string_pretty(&response).unwrap());
        }
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_v3_api::modify_gtt_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_v3_api::modify_gtt_order: {e}"),
    }
}
```
