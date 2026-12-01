## Place Single Leg GTT Order

Places a GTT order with only an entry trigger.

```rust
use upstox_client::apis::{order_v3_api, Error};
use upstox_client::models::gtt_place_order_request::{Product, TransactionType, Type};
use upstox_client::models::gtt_rule::{Strategy, TriggerType};
use upstox_client::models::{GttPlaceOrderRequest, GttRule};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let rules = vec![
        GttRule::new(Strategy::Entry, TriggerType::Above, 7.0),
    ];
    let body = GttPlaceOrderRequest::new(Type::Single, 1, Product::D, rules, "NSE_EQ|INE669E01016".into(), TransactionType::Buy);

    match order_v3_api::place_gtt_order(&configuration, body, None, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => {
            println!("GTT order response:");
            println!("{}", serde_json::to_string_pretty(&response).unwrap());
        }
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_v3_api::place_gtt_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_v3_api::place_gtt_order: {e}"),
    }
}
```

## Place Multiple Leg GTT Order

Places a GTT order with entry, target and stop-loss legs.

```rust
use upstox_client::apis::{order_v3_api, Error};
use upstox_client::models::gtt_place_order_request::{Product, TransactionType, Type};
use upstox_client::models::gtt_rule::{Strategy, TriggerType};
use upstox_client::models::{GttPlaceOrderRequest, GttRule};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let rules = vec![
        GttRule::new(Strategy::Entry, TriggerType::Above, 7.0),
        GttRule::new(Strategy::Target, TriggerType::Immediate, 9.0),
        GttRule::new(Strategy::Stoploss, TriggerType::Immediate, 5.0),
    ];
    let body = GttPlaceOrderRequest::new(Type::Multiple, 1, Product::D, rules, "NSE_EQ|INE669E01016".into(), TransactionType::Buy);

    match order_v3_api::place_gtt_order(&configuration, body, None, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => {
            println!("GTT order response:");
            println!("{}", serde_json::to_string_pretty(&response).unwrap());
        }
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling order_v3_api::place_gtt_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling order_v3_api::place_gtt_order: {e}"),
    }
}
```
