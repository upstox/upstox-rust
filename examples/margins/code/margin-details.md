## Get margin details for equity delivery orders

Required margin for a delivery BUY of 5 shares of an equity instrument.

```rust
use upstox_client::apis::{charge_api, Error};
use upstox_client::models::{Instrument, MarginRequest};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let instruments = vec![Instrument::new("NSE_EQ|INE528G01035".into(), 5, "D".into(), "BUY".into())];
    let body = MarginRequest::new(instruments);

    match charge_api::post_margin(&configuration, body).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling charge_api::post_margin: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling charge_api::post_margin: {e}"),
    }
}
```

## Get margin details for future delivery orders

Required margin for a delivery BUY of one lot (65 units) of a Nifty futures contract.

```rust
use upstox_client::apis::{charge_api, Error};
use upstox_client::models::{Instrument, MarginRequest};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let instruments = vec![Instrument::new("NSE_FO|67118".into(), 65, "D".into(), "BUY".into())];
    let body = MarginRequest::new(instruments);

    match charge_api::post_margin(&configuration, body).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling charge_api::post_margin: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling charge_api::post_margin: {e}"),
    }
}
```

## Get margin details for option delivery orders

Required margin for a delivery BUY of one lot (65 units) of a Nifty option contract.

```rust
use upstox_client::apis::{charge_api, Error};
use upstox_client::models::{Instrument, MarginRequest};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let instruments = vec![Instrument::new("NSE_FO|53628".into(), 65, "D".into(), "BUY".into())];
    let body = MarginRequest::new(instruments);

    match charge_api::post_margin(&configuration, body).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling charge_api::post_margin: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling charge_api::post_margin: {e}"),
    }
}
```

## Get margin details for MCX delivery orders

Required margin for a delivery BUY of 5 lots of a crude oil futures contract on MCX.

```rust
use upstox_client::apis::{charge_api, Error};
use upstox_client::models::{Instrument, MarginRequest};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let instruments = vec![Instrument::new("MCX_FO|585909".into(), 5, "D".into(), "BUY".into())];
    let body = MarginRequest::new(instruments);

    match charge_api::post_margin(&configuration, body).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling charge_api::post_margin: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling charge_api::post_margin: {e}"),
    }
}
```

## Get margin details for currency delivery orders

Required margin for a delivery BUY of 5 lots of a USD-INR futures contract.

```rust
use upstox_client::apis::{charge_api, Error};
use upstox_client::models::{Instrument, MarginRequest};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let instruments = vec![Instrument::new("NCD_FO|5282".into(), 5, "D".into(), "BUY".into())];
    let body = MarginRequest::new(instruments);

    match charge_api::post_margin(&configuration, body).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling charge_api::post_margin: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling charge_api::post_margin: {e}"),
    }
}
```
