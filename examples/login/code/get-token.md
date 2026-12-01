## Get access token using auth code

Exchanges the authorization code from the login redirect for an access token.

```rust
use upstox_client::apis::{login_api, Error};
use upstox_client::apis::configuration::Configuration;

#[tokio::main]
async fn main() {
    let configuration = Configuration::new();

    let code = "{your_auth_code}";
    let client_id = "{your_client_id}";
    let client_secret = "{your_client_secret}";
    let redirect_uri = "{your_redirect_url}";
    let grant_type = "authorization_code";

    match login_api::token(&configuration, code, client_id, client_secret, redirect_uri, grant_type, None).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling login_api::token: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling login_api::token: {e}"),
    }
}
```
