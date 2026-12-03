## Get data with a 1-minute interval

Historical candles from 2025-01-01 to 2025-01-02 using unit `minutes` and interval `1`.

```rust
use upstox_client::apis::{history_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_v3_api::get_historical_candle_data_range(&configuration, "NSE_EQ|INE848E01016", "minutes", 1, "2025-01-02", "2025-01-01").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_v3_api::get_historical_candle_data_range: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_v3_api::get_historical_candle_data_range: {e}"),
    }
}
```

## Get data with a 3-minute interval

Historical candles from 2025-01-01 to 2025-01-02 using unit `minutes` and interval `3`.

```rust
use upstox_client::apis::{history_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_v3_api::get_historical_candle_data_range(&configuration, "NSE_EQ|INE848E01016", "minutes", 3, "2025-01-02", "2025-01-01").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_v3_api::get_historical_candle_data_range: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_v3_api::get_historical_candle_data_range: {e}"),
    }
}
```

## Get data with a 15-minute interval

Historical candles from 2025-01-01 to 2025-01-04 using unit `minutes` and interval `15`.

```rust
use upstox_client::apis::{history_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_v3_api::get_historical_candle_data_range(&configuration, "NSE_EQ|INE848E01016", "minutes", 15, "2025-01-04", "2025-01-01").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_v3_api::get_historical_candle_data_range: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_v3_api::get_historical_candle_data_range: {e}"),
    }
}
```

## Get data with a 1-hour interval

Historical candles from 2025-01-01 to 2025-02-01 using unit `hours` and interval `1`.

```rust
use upstox_client::apis::{history_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_v3_api::get_historical_candle_data_range(&configuration, "NSE_EQ|INE848E01016", "hours", 1, "2025-02-01", "2025-01-01").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_v3_api::get_historical_candle_data_range: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_v3_api::get_historical_candle_data_range: {e}"),
    }
}
```

## Get data with a 4-hour interval

Historical candles from 2025-01-01 to 2025-02-01 using unit `hours` and interval `4`.

```rust
use upstox_client::apis::{history_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_v3_api::get_historical_candle_data_range(&configuration, "NSE_EQ|INE848E01016", "hours", 4, "2025-02-01", "2025-01-01").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_v3_api::get_historical_candle_data_range: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_v3_api::get_historical_candle_data_range: {e}"),
    }
}
```

## Get data with a daily interval

Historical candles from 2025-01-01 to 2025-03-01 using unit `days` and interval `1`.

```rust
use upstox_client::apis::{history_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_v3_api::get_historical_candle_data_range(&configuration, "NSE_EQ|INE848E01016", "days", 1, "2025-03-01", "2025-01-01").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_v3_api::get_historical_candle_data_range: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_v3_api::get_historical_candle_data_range: {e}"),
    }
}
```

## Get data with a weekly interval

Historical candles from 2024-01-01 to 2025-01-01 using unit `weeks` and interval `1`.

```rust
use upstox_client::apis::{history_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_v3_api::get_historical_candle_data_range(&configuration, "NSE_EQ|INE848E01016", "weeks", 1, "2025-01-01", "2024-01-01").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_v3_api::get_historical_candle_data_range: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_v3_api::get_historical_candle_data_range: {e}"),
    }
}
```

## Get data with a monthly interval

Historical candles from 2010-01-01 to 2025-01-01 using unit `months` and interval `1`.

```rust
use upstox_client::apis::{history_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_v3_api::get_historical_candle_data_range(&configuration, "NSE_EQ|INE848E01016", "months", 1, "2025-01-01", "2010-01-01").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_v3_api::get_historical_candle_data_range: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_v3_api::get_historical_candle_data_range: {e}"),
    }
}
```
