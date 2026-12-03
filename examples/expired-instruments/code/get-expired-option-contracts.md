## Get Expired Option Contracts for given instrument with expiry date

Lists the expired option contracts of Nifty 50 for one expiry date.

```rust
use upstox_client::apis::{expired_instrument_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match expired_instrument_api::get_expired_option_contracts(&configuration, "NSE_INDEX|Nifty 50", "2025-04-30").await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling expired_instrument_api::get_expired_option_contracts: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling expired_instrument_api::get_expired_option_contracts: {e}"),
    }
}
```
