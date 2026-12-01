## Get mutual fund order by id

Fetches one mutual fund order.

```rust
use upstox_client::apis::{mutual_fund_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let order_id = "{your_mf_order_id}";

    match mutual_fund_api::get_mutual_fund_order(&configuration, order_id).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling mutual_fund_api::get_mutual_fund_order: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling mutual_fund_api::get_mutual_fund_order: {e}"),
    }
}
```
