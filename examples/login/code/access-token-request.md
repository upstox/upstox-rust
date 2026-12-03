## Access token request

Starts the access-token request flow for an individual (indie) user.

```rust
use upstox_client::apis::{login_api, Error};
use upstox_client::apis::configuration::Configuration;
use upstox_client::models::IndieUserTokenRequest;

#[tokio::main]
async fn main() {
    let configuration = Configuration::new();

    let body = IndieUserTokenRequest { client_secret: Some("****".into()), ..IndieUserTokenRequest::new() };

    match login_api::init_token_request_for_indie_user(&configuration, "*****", body).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling login_api::init_token_request_for_indie_user: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling login_api::init_token_request_for_indie_user: {e}"),
    }
}
```
