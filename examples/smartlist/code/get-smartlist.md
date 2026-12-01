## Get smartlist options

Top traded index options, first page of 50.

```rust
use upstox_client::apis::{market_holidays_and_timings_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    // asset_type: INDEX | STOCK | COMMODITY
    // category: TOP_TRADED, MOST_ACTIVE, OI_GAINERS, OI_LOSERS, PRICE_GAINERS, PRICE_LOSERS, IV_GAINERS, IV_LOSERS, UNDER_5000, UNDER_10000
    match market_holidays_and_timings_api::get_smartlist_options(&configuration, Some("INDEX"), Some("TOP_TRADED"), Some(1), Some(50)).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_holidays_and_timings_api::get_smartlist_options: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_smartlist_options: {e}"),
    }
}
```

## Get smartlist futures

Most active stock futures, first page of 50.

```rust
use upstox_client::apis::{market_holidays_and_timings_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    // asset_type: INDEX | STOCK | COMMODITY
    // category: TOP_TRADED, MOST_ACTIVE, OI_GAINERS, OI_LOSERS, PRICE_GAINERS, PRICE_LOSERS, PREMIUM, DISCOUNT
    match market_holidays_and_timings_api::get_smartlist_futures(&configuration, Some("STOCK"), Some("MOST_ACTIVE"), Some(1), Some(50)).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_holidays_and_timings_api::get_smartlist_futures: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_smartlist_futures: {e}"),
    }
}
```

## Get smartlist MTF

MTF (Margin Trade Funding) stocks enriched with live LTP, first page of 50.

```rust
use upstox_client::apis::{market_holidays_and_timings_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match market_holidays_and_timings_api::get_smartlist_mtf(&configuration, Some(1), Some(50)).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_holidays_and_timings_api::get_smartlist_mtf: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_smartlist_mtf: {e}"),
    }
}
```
