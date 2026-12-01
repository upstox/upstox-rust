## Get Option Greek fields

Delta, gamma, theta, vega and IV of one option contract.

```rust
use upstox_client::apis::{market_quote_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    // For a single instrument
    match market_quote_v3_api::get_market_quote_option_greek(&configuration, Some("NSE_FO|53628")).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_quote_v3_api::get_market_quote_option_greek: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_quote_v3_api::get_market_quote_option_greek: {e}"),
    }
}
```

## Get Option Greek fields for multiple instruments keys

Greeks for a comma-separated list of option contracts.

```rust
use upstox_client::apis::{market_quote_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    // For multiple instruments
    match market_quote_v3_api::get_market_quote_option_greek(&configuration, Some("NSE_FO|53628,NSE_FO|53630")).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_quote_v3_api::get_market_quote_option_greek: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_quote_v3_api::get_market_quote_option_greek: {e}"),
    }
}
```
