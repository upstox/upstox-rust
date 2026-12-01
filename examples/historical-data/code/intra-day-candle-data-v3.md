## Get data with a 1-minute interval

Today's candles using unit `minutes` and interval `1`.

```rust
use upstox_client::apis::{history_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_v3_api::get_intra_day_candle_data(&configuration, "NSE_EQ|INE848E01016", "minutes", 1).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_v3_api::get_intra_day_candle_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_v3_api::get_intra_day_candle_data: {e}"),
    }
}
```

## Get data with a 3-minute interval

Today's candles using unit `minutes` and interval `3`.

```rust
use upstox_client::apis::{history_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_v3_api::get_intra_day_candle_data(&configuration, "NSE_EQ|INE848E01016", "minutes", 3).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_v3_api::get_intra_day_candle_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_v3_api::get_intra_day_candle_data: {e}"),
    }
}
```

## Get data with a 5-minute interval

Today's candles using unit `minutes` and interval `5`.

```rust
use upstox_client::apis::{history_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_v3_api::get_intra_day_candle_data(&configuration, "NSE_EQ|INE848E01016", "minutes", 5).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_v3_api::get_intra_day_candle_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_v3_api::get_intra_day_candle_data: {e}"),
    }
}
```

## Get data with a 15-minute interval

Today's candles using unit `minutes` and interval `15`.

```rust
use upstox_client::apis::{history_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_v3_api::get_intra_day_candle_data(&configuration, "NSE_EQ|INE848E01016", "minutes", 15).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_v3_api::get_intra_day_candle_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_v3_api::get_intra_day_candle_data: {e}"),
    }
}
```

## Get data with a 30-minute interval

Today's candles using unit `minutes` and interval `30`.

```rust
use upstox_client::apis::{history_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_v3_api::get_intra_day_candle_data(&configuration, "NSE_EQ|INE848E01016", "minutes", 30).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_v3_api::get_intra_day_candle_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_v3_api::get_intra_day_candle_data: {e}"),
    }
}
```

## Get data with a 1-hour interval

Today's candles using unit `hours` and interval `1`.

```rust
use upstox_client::apis::{history_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_v3_api::get_intra_day_candle_data(&configuration, "NSE_EQ|INE848E01016", "hours", 1).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_v3_api::get_intra_day_candle_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_v3_api::get_intra_day_candle_data: {e}"),
    }
}
```

## Get data with a 2-hour interval

Today's candles using unit `hours` and interval `2`.

```rust
use upstox_client::apis::{history_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_v3_api::get_intra_day_candle_data(&configuration, "NSE_EQ|INE848E01016", "hours", 2).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_v3_api::get_intra_day_candle_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_v3_api::get_intra_day_candle_data: {e}"),
    }
}
```

## Get current day data

Today's candles using unit `days` and interval `1`.

```rust
use upstox_client::apis::{history_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_v3_api::get_intra_day_candle_data(&configuration, "NSE_EQ|INE848E01016", "days", 1).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_v3_api::get_intra_day_candle_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_v3_api::get_intra_day_candle_data: {e}"),
    }
}
```
