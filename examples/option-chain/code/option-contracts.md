## Get option contracts of an instrument key

All option contracts of Nifty 50 across expiries.

```rust
use upstox_client::apis::{options_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match options_api::get_option_contracts(&configuration, "NSE_INDEX|Nifty 50", None).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling options_api::get_option_contracts: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling options_api::get_option_contracts: {e}"),
    }
}
```

## Get option contracts of an instrument key with expiry date

Nifty 50 option contracts for a single expiry.

```rust
use upstox_client::apis::{options_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match options_api::get_option_contracts(&configuration, "NSE_INDEX|Nifty 50", Some("2027-12-28")).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling options_api::get_option_contracts: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling options_api::get_option_contracts: {e}"),
    }
}
```
