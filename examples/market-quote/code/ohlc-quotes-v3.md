## Get ohlc (open, high, low, close) market quotes

Daily OHLC of one instrument.

```rust
use upstox_client::apis::{market_quote_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    // For a single instrument
    match market_quote_v3_api::get_market_quote_ohlc(&configuration, "1d", Some("NSE_EQ|INE669E01016")).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_quote_v3_api::get_market_quote_ohlc: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_quote_v3_api::get_market_quote_ohlc: {e}"),
    }
}
```

## Get ohlc (open, high, low, close) market quotes for multiple instrument keys

Daily OHLC for a comma-separated list of instruments.

```rust
use upstox_client::apis::{market_quote_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    // For multiple instruments
    match market_quote_v3_api::get_market_quote_ohlc(&configuration, "1d", Some("NSE_EQ|INE669E01016,NSE_EQ|INE848E01016")).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_quote_v3_api::get_market_quote_ohlc: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_quote_v3_api::get_market_quote_ohlc: {e}"),
    }
}
```
