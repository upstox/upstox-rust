## Get kill switch status

Kill switch state of every segment.

```rust
use upstox_client::apis::{user_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match user_api::get_kill_switch(&configuration).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling user_api::get_kill_switch: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling user_api::get_kill_switch: {e}"),
    }
}
```

## Update kill switch

Disables trading in the NSE_EQ and NSE_FO segments.

```rust
use upstox_client::apis::{user_api, Error};
use upstox_client::models::kill_switch_segment_update_request::{Action, Segment};
use upstox_client::models::KillSwitchSegmentUpdateRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let segments = vec![
        KillSwitchSegmentUpdateRequest::new(Segment::NseEq, Action::Disable),
        KillSwitchSegmentUpdateRequest::new(Segment::NseFo, Action::Disable),
    ];

    match user_api::update_kill_switch(&configuration, segments).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling user_api::update_kill_switch: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling user_api::update_kill_switch: {e}"),
    }
}
```
