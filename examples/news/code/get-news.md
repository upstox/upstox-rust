## Get news by instrument keys

News articles for one or more instrument keys.

```rust
use upstox_client::apis::{news_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match news_api::get_news(&configuration, "instrument_keys", Some("NSE_EQ|INE669E01016"), None, None).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling news_api::get_news: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling news_api::get_news: {e}"),
    }
}
```

## Get news by instrument keys with pagination

First page of 10 articles for an instrument key.

```rust
use upstox_client::apis::{news_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match news_api::get_news(&configuration, "instrument_keys", Some("NSE_EQ|INE669E01016"), Some(1), Some(10)).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling news_api::get_news: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling news_api::get_news: {e}"),
    }
}
```

## Get news by positions

News for the instruments in your open positions.

```rust
use upstox_client::apis::{news_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match news_api::get_news(&configuration, "positions", None, None, None).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling news_api::get_news: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling news_api::get_news: {e}"),
    }
}
```

## Get news by holdings

News for the instruments in your holdings.

```rust
use upstox_client::apis::{news_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match news_api::get_news(&configuration, "holdings", None, None, None).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling news_api::get_news: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling news_api::get_news: {e}"),
    }
}
```
