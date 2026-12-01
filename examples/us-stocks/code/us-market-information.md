## Get US market status

Current open/close status of the US market.

```rust
use upstox_client::apis::{us_market_holidays_and_timings_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match us_market_holidays_and_timings_api::get_us_market_status(&configuration).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling us_market_holidays_and_timings_api::get_us_market_status: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling us_market_holidays_and_timings_api::get_us_market_status: {e}"),
    }
}
```

## Get US market holidays for the year

Lists all US market holidays of the current year.

```rust
use upstox_client::apis::{us_market_holidays_and_timings_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match us_market_holidays_and_timings_api::get_us_holidays(&configuration).await {
        Ok(response) => {
            for holiday in response.data.unwrap_or_default() {
                println!("{} {}", holiday.date.unwrap_or_default(), holiday.holiday_type.map(|t| format!("{t:?}")).unwrap_or_default());
            }
        }
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling us_market_holidays_and_timings_api::get_us_holidays: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling us_market_holidays_and_timings_api::get_us_holidays: {e}"),
    }
}
```

## Get US market holiday on a date

Holiday details for one date.

```rust
use upstox_client::apis::{us_market_holidays_and_timings_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    // Empty list when the date is not a holiday
    match us_market_holidays_and_timings_api::get_us_holiday(&configuration, "2026-11-26").await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling us_market_holidays_and_timings_api::get_us_holiday: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling us_market_holidays_and_timings_api::get_us_holiday: {e}"),
    }
}
```

## Get US market timings on a date

US trading sessions on one date.

```rust
use upstox_client::apis::{us_market_holidays_and_timings_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    // Regular and overnight sessions; empty list when the market is closed
    match us_market_holidays_and_timings_api::get_us_exchange_timings(&configuration, "2026-11-27").await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling us_market_holidays_and_timings_api::get_us_exchange_timings: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling us_market_holidays_and_timings_api::get_us_exchange_timings: {e}"),
    }
}
```
