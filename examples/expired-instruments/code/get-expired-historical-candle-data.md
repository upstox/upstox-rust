## Get Historical Candle Data for Expired Instruments

Fetches 1-minute candles for an expired instrument key (`<segment>|<token>|<expiry>`).

```rust
use upstox_client::apis::{expired_instrument_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match expired_instrument_api::get_expired_historical_candle_data(&configuration, "NSE_FO|54452|24-04-2025", "1minute", "2025-04-24", "2025-04-24").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling expired_instrument_api::get_expired_historical_candle_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling expired_instrument_api::get_expired_historical_candle_data: {e}"),
    }
}
```
