## Get full market quote

Full quote (OHLC, depth, OI, circuit limits) for one instrument.

```rust
use upstox_client::apis::{market_quote_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    // For a single instrument
    match market_quote_v3_api::get_full_market_quote_v3(&configuration, Some("NSE_EQ|INE848E01016")).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_quote_v3_api::get_full_market_quote_v3: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_quote_v3_api::get_full_market_quote_v3: {e}"),
    }
}
```

## Get full market quote for multiple instrument keys

Pass a comma-separated list of instrument keys.

```rust
use upstox_client::apis::{market_quote_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    // For multiple instruments (up to 500 in one call)
    match market_quote_v3_api::get_full_market_quote_v3(&configuration, Some("NSE_EQ|INE848E01016,NSE_EQ|INE669E01016")).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling market_quote_v3_api::get_full_market_quote_v3: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling market_quote_v3_api::get_full_market_quote_v3: {e}"),
    }
}
```

## Read fields from the full market quote response

Walks the quote map and prints the main fields, OHLC and market depth.

```rust
use upstox_client::apis::{market_quote_v3_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    let response = match market_quote_v3_api::get_full_market_quote_v3(&configuration, Some("NSE_EQ|INE848E01016")).await {
        Ok(response) => response,
        Err(Error::ResponseError(r)) => return eprintln!("Exception when calling market_quote_v3_api::get_full_market_quote_v3: HTTP {} {}", r.status, r.content),
        Err(e) => return eprintln!("Exception when calling market_quote_v3_api::get_full_market_quote_v3: {e}"),
    };
    // data is a map keyed by "<exchange>:<trading_symbol>"
    for (key, quote) in response.data.unwrap_or_default() {
        println!("{key}");
        println!("  symbol                : {}", quote.symbol.unwrap_or_default());
        println!("  instrument_token      : {}", quote.instrument_token.unwrap_or_default());
        println!("  last_price            : {:.2}", quote.last_price.unwrap_or_default());
        println!("  volume                : {}", quote.volume.unwrap_or_default());
        println!("  average_price         : {:.2}", quote.average_price.unwrap_or_default());
        println!("  net_change            : {:.2}", quote.net_change.unwrap_or_default());
        println!("  prev_close_price      : {:.2}", quote.prev_close_price.unwrap_or_default());
        println!("  lower_circuit_limit   : {:.2}", quote.lower_circuit_limit.unwrap_or_default());
        println!("  upper_circuit_limit   : {:.2}", quote.upper_circuit_limit.unwrap_or_default());
        println!("  year_high / year_low  : {:.2} / {:.2}", quote.year_high.unwrap_or_default(), quote.year_low.unwrap_or_default());
        println!("  oi / previous_oi      : {:.0} / {:.0}", quote.oi.unwrap_or_default(), quote.previous_oi.unwrap_or_default());
        println!("  cas_eligible          : {}", quote.cas_eligible.unwrap_or_default());
        // Nested OHLC snapshot
        if let Some(ohlc) = quote.ohlc {
            println!("  ohlc                  : {:.2} {:.2} {:.2} {:.2}", ohlc.open.unwrap_or_default(), ohlc.high.unwrap_or_default(),
                     ohlc.low.unwrap_or_default(), ohlc.close.unwrap_or_default());
        }
        // Nested market depth (top 5 bids and asks)
        if let Some(depth) = quote.depth {
            for bid in depth.buy.unwrap_or_default() {
                println!("  bid: {:.2} {} {}", bid.price.unwrap_or_default(), bid.quantity.unwrap_or_default(), bid.orders.unwrap_or_default());
            }
            for ask in depth.sell.unwrap_or_default() {
                println!("  ask: {:.2} {} {}", ask.price.unwrap_or_default(), ask.quantity.unwrap_or_default(), ask.orders.unwrap_or_default());
            }
        }
    }
}
```
