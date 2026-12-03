## Get market holidays for current year

Lists all exchange holidays of the current year.

```rust
use upstox_client::apis::{market_holidays_and_timings_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match market_holidays_and_timings_api::get_holidays(&configuration).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_holidays_and_timings_api::get_holidays: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_holidays: {e}"),
    }
}
```

## Get market holiday status of a date

Holiday details for one date.

```rust
use upstox_client::apis::{market_holidays_and_timings_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match market_holidays_and_timings_api::get_holiday(&configuration, "2024-01-22").await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_holidays_and_timings_api::get_holiday: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_holiday: {e}"),
    }
}
```
