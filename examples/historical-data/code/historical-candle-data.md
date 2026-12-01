## Get historical candle data with a 1-minute interval

V2 `1minute` candles between 2023-11-12 and 2023-11-13.

```rust
use upstox_client::apis::{history_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_api::get_historical_candle_data_range(&configuration, "NSE_EQ|INE669E01016", "1minute", "2023-11-13", "2023-11-12").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_api::get_historical_candle_data_range: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_api::get_historical_candle_data_range: {e}"),
    }
}
```

## Get data with a 30-minute interval

V2 `30minute` candles between 2023-11-12 and 2023-11-13.

```rust
use upstox_client::apis::{history_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_api::get_historical_candle_data_range(&configuration, "NSE_EQ|INE669E01016", "30minute", "2023-11-13", "2023-11-12").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_api::get_historical_candle_data_range: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_api::get_historical_candle_data_range: {e}"),
    }
}
```

## Get data with a daily interval

V2 `day` candles between 2023-11-12 and 2023-11-13.

```rust
use upstox_client::apis::{history_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_api::get_historical_candle_data_range(&configuration, "NSE_EQ|INE669E01016", "day", "2023-11-13", "2023-11-12").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_api::get_historical_candle_data_range: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_api::get_historical_candle_data_range: {e}"),
    }
}
```

## Get data with a weekly interval

V2 `week` candles between 2023-10-13 and 2023-11-13.

```rust
use upstox_client::apis::{history_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_api::get_historical_candle_data_range(&configuration, "NSE_EQ|INE669E01016", "week", "2023-11-13", "2023-10-13").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_api::get_historical_candle_data_range: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_api::get_historical_candle_data_range: {e}"),
    }
}
```

## Get data with a monthly interval

V2 `month` candles between 2022-10-13 and 2023-11-13.

```rust
use upstox_client::apis::{history_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_api::get_historical_candle_data_range(&configuration, "NSE_EQ|INE669E01016", "month", "2023-11-13", "2022-10-13").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_api::get_historical_candle_data_range: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_api::get_historical_candle_data_range: {e}"),
    }
}
```

## Get historical candle data with a 1-minute interval

V2 `1minute` candles up to 2023-11-13 (no from date).

```rust
use upstox_client::apis::{history_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_api::get_historical_candle_data(&configuration, "NSE_EQ|INE669E01016", "1minute", "2023-11-13").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_api::get_historical_candle_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_api::get_historical_candle_data: {e}"),
    }
}
```

## Get data with a 30-minute interval

V2 `30minute` candles up to 2023-11-13 (no from date).

```rust
use upstox_client::apis::{history_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_api::get_historical_candle_data(&configuration, "NSE_EQ|INE669E01016", "30minute", "2023-11-13").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_api::get_historical_candle_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_api::get_historical_candle_data: {e}"),
    }
}
```

## Get data with a daily interval

V2 `day` candles up to 2023-11-13 (no from date).

```rust
use upstox_client::apis::{history_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_api::get_historical_candle_data(&configuration, "NSE_EQ|INE669E01016", "day", "2023-11-13").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_api::get_historical_candle_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_api::get_historical_candle_data: {e}"),
    }
}
```

## Get data with a weekly interval

V2 `week` candles up to 2023-11-13 (no from date).

```rust
use upstox_client::apis::{history_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_api::get_historical_candle_data(&configuration, "NSE_EQ|INE669E01016", "week", "2023-11-13").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_api::get_historical_candle_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_api::get_historical_candle_data: {e}"),
    }
}
```

## Get data with a monthly interval

V2 `month` candles up to 2023-11-13 (no from date).

```rust
use upstox_client::apis::{history_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match history_api::get_historical_candle_data(&configuration, "NSE_EQ|INE669E01016", "month", "2023-11-13").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling history_api::get_historical_candle_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling history_api::get_historical_candle_data: {e}"),
    }
}
```
