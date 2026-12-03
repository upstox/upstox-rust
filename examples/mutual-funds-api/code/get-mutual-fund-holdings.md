## Get mutual fund holdings

Lists your mutual fund holdings.

```rust
use upstox_client::apis::{mutual_fund_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match mutual_fund_api::get_mutual_fund_holdings(&configuration).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling mutual_fund_api::get_mutual_fund_holdings: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling mutual_fund_api::get_mutual_fund_holdings: {e}"),
    }
}
```
