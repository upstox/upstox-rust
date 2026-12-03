## Get user holdings

Lists your long-term holdings.

```rust
use upstox_client::apis::{portfolio_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match portfolio_api::get_holdings(&configuration).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling portfolio_api::get_holdings: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling portfolio_api::get_holdings: {e}"),
    }
}
```
