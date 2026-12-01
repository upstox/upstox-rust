## Get user MTF positions

Lists your Margin Trade Funding positions.

```rust
use upstox_client::apis::{portfolio_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match portfolio_api::get_mtf_positions(&configuration).await {
        Ok(response) => {
            println!("MTF positions:");
            println!("{}", serde_json::to_string_pretty(&response).unwrap());
        }
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling portfolio_api::get_mtf_positions: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling portfolio_api::get_mtf_positions: {e}"),
    }
}
```
