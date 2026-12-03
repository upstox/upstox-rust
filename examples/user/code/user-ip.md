## Get user IPs

Static IPs registered for order placement.

```rust
use upstox_client::apis::{user_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match user_api::get_user_ips(&configuration).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling user_api::get_user_ips: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling user_api::get_user_ips: {e}"),
    }
}
```

## Update user IP

Sets the primary static IP.

```rust
use upstox_client::apis::{user_api, Error};
use upstox_client::models::UpdateUserIpRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let body = UpdateUserIpRequest { primary_ip: Some("1.2.3.4".into()), ..UpdateUserIpRequest::new() };

    match user_api::update_user_ip(&configuration, body).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling user_api::update_user_ip: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling user_api::update_user_ip: {e}"),
    }
}
```
