## Get Payout History

Lists withdrawals from your trading account.

```rust
use upstox_client::apis::{user_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match user_api::get_payout_history(&configuration).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling user_api::get_payout_history: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling user_api::get_payout_history: {e}"),
    }
}
```
