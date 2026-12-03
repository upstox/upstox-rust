## Get user profile information using access token

Name, email, exchanges and products enabled for the user.

```rust
use upstox_client::apis::{user_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match user_api::get_profile(&configuration).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling user_api::get_profile: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling user_api::get_profile: {e}"),
    }
}
```
