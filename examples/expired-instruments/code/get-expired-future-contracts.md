## Get Expired Future Contracts for given instrument with expiry date

Lists the expired future contracts of Nifty 50 for one expiry date.

```rust
use upstox_client::apis::{expired_instrument_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match expired_instrument_api::get_expired_future_contracts(&configuration, "NSE_INDEX|Nifty 50", "2024-11-27").await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling expired_instrument_api::get_expired_future_contracts: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling expired_instrument_api::get_expired_future_contracts: {e}"),
    }
}
```
