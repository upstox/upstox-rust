## Get Expiries for given instrument

Lists every past expiry date available for Nifty 50.

```rust
use upstox_client::apis::{expired_instrument_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match expired_instrument_api::get_expiries(&configuration, "NSE_INDEX|Nifty 50").await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling expired_instrument_api::get_expiries: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling expired_instrument_api::get_expiries: {e}"),
    }
}
```
