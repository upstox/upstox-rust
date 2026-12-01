## Get ltp (last traded price) market quotes

V2 last traded price of one instrument.

```rust
use upstox_client::apis::{market_quote_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match market_quote_api::ltp(&configuration, Some("NSE_EQ|INE669E01016"), None).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_quote_api::ltp: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_quote_api::ltp: {e}"),
    }
}
```

## Get ltp (last traded price) market quotes for multiple instruments keys

V2 last traded prices for a comma-separated list of instruments.

```rust
use upstox_client::apis::{market_quote_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match market_quote_api::ltp(&configuration, Some("NSE_EQ|INE669E01016,NSE_EQ|INE848E01016"), None).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_quote_api::ltp: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_quote_api::ltp: {e}"),
    }
}
```
