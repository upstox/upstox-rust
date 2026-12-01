## Get OI Data

Open interest of Nifty 50 options for one expiry on one date.

```rust
use upstox_client::apis::{market_holidays_and_timings_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match market_holidays_and_timings_api::get_oi_data(&configuration, "NSE_INDEX|Nifty 50", "2027-12-28", "2026-11-27").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_holidays_and_timings_api::get_oi_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_oi_data: {e}"),
    }
}
```

## Get Change in OI Data

Change in open interest over 5-minute intervals.

```rust
use upstox_client::apis::{market_holidays_and_timings_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match market_holidays_and_timings_api::get_change_oi_data(&configuration, "NSE_INDEX|Nifty 50", "2027-12-28", "2026-11-27", 5).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_holidays_and_timings_api::get_change_oi_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_change_oi_data: {e}"),
    }
}
```

## Get PCR Data

Put-call ratio in 30-minute buckets.

```rust
use upstox_client::apis::{market_holidays_and_timings_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match market_holidays_and_timings_api::get_pcr_data(&configuration, "NSE_INDEX|Nifty 50", "2027-12-28", "2026-11-27", 30).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_holidays_and_timings_api::get_pcr_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_pcr_data: {e}"),
    }
}
```

## Get Max Pain Data

Max pain strike in 30-minute buckets.

```rust
use upstox_client::apis::{market_holidays_and_timings_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match market_holidays_and_timings_api::get_max_pain_data(&configuration, "NSE_INDEX|Nifty 50", "2027-12-28", "2026-11-27", 30).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_holidays_and_timings_api::get_max_pain_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_max_pain_data: {e}"),
    }
}
```

## Get FII Data

Daily FII activity in the NSE cash segment.

```rust
use upstox_client::apis::{market_holidays_and_timings_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match market_holidays_and_timings_api::get_fii_data(&configuration, "NSE_EQ|CASH", "1D", None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_holidays_and_timings_api::get_fii_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_fii_data: {e}"),
    }
}
```

## Get FII Data with Date Filter

Monthly FII activity in index futures since 2026-01-01.

```rust
use upstox_client::apis::{market_holidays_and_timings_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match market_holidays_and_timings_api::get_fii_data(&configuration, "NSE_FO|INDEX_FUTURES", "1M", Some("2026-01-01")).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_holidays_and_timings_api::get_fii_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_fii_data: {e}"),
    }
}
```

## Get DII Data

Daily DII activity in the NSE cash segment.

```rust
use upstox_client::apis::{market_holidays_and_timings_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match market_holidays_and_timings_api::get_dii_data(&configuration, "NSE_EQ|CASH", "1D", None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_holidays_and_timings_api::get_dii_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_dii_data: {e}"),
    }
}
```
