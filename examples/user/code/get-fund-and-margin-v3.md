## Get equity and commodity funds (v3)

Available funds and margin used through the V3 endpoint.

```rust
use upstox_client::apis::{user_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match user_api::get_user_fund_margin_v3(&configuration).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling user_api::get_user_fund_margin_v3: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling user_api::get_user_fund_margin_v3: {e}"),
    }
}
```
