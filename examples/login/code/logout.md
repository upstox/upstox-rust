## Logout Request

Invalidates the current access token.

```rust
use upstox_client::apis::{login_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    match login_api::logout(&configuration).await {
        Ok(response) => println!("logged out: {}", response.data.unwrap_or(false)),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling login_api::logout: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling login_api::logout: {e}"),
    }
}
```
