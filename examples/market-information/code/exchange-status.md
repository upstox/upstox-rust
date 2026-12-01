## Get market status for a particular exchange

Current open/close status of NSE.

```rust
use upstox_client::apis::{market_holidays_and_timings_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match market_holidays_and_timings_api::get_market_status(&configuration, "NSE").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_holidays_and_timings_api::get_market_status: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_market_status: {e}"),
    }
}
```
