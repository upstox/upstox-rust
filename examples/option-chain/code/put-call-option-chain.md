## Get put/call option chain

Put and call legs per strike for one Nifty 50 expiry.

```rust
use upstox_client::apis::{options_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match options_api::get_put_call_option_chain(&configuration, "NSE_INDEX|Nifty 50", "2027-12-28").await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling options_api::get_put_call_option_chain: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling options_api::get_put_call_option_chain: {e}"),
    }
}
```
