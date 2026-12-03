## Get intraday candle data with a 1-minute interval

Today's V2 `1minute` candles.

```rust
use upstox_client::apis::{history_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_api::get_intra_day_candle_data(&configuration, "NSE_EQ|INE669E01016", "1minute").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_api::get_intra_day_candle_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_api::get_intra_day_candle_data: {e}"),
    }
}
```

## Get intraday candle data with a 30-minute interval

Today's V2 `30minute` candles.

```rust
use upstox_client::apis::{history_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_api::get_intra_day_candle_data(&configuration, "NSE_EQ|INE669E01016", "30minute").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_api::get_intra_day_candle_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_api::get_intra_day_candle_data: {e}"),
    }
}
```
