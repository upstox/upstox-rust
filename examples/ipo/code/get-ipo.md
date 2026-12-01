## Get IPO listing

Lists IPOs.

```rust
use upstox_client::apis::{ipo_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match ipo_api::get_ipo_listing(&configuration, None, None, None, None).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling ipo_api::get_ipo_listing: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling ipo_api::get_ipo_listing: {e}"),
    }
}
```

## Get IPO listing with filters and pagination

Lists open regular (non-SME) IPOs, 20 per page.

```rust
use upstox_client::apis::{ipo_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    // Status: open | closed | listed | upcoming; issue type: regular | sme

    match ipo_api::get_ipo_listing(&configuration, Some("open"), Some("regular"), Some("1"), Some("20")).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling ipo_api::get_ipo_listing: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling ipo_api::get_ipo_listing: {e}"),
    }
}
```

## Get IPO details by id

Fetches price band, lot size and dates for one IPO.

```rust
use upstox_client::apis::{ipo_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    // The id is the IPO slug id returned by ipo_api::get_ipo_listing
    let ipo_id = "{ipo_slug_id}";

    match ipo_api::get_ipo_details(&configuration, ipo_id).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling ipo_api::get_ipo_details: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling ipo_api::get_ipo_details: {e}"),
    }
}
```
