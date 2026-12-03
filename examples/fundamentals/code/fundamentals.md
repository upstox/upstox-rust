## Get Company Profile

Company profile for an ISIN.

```rust
use upstox_client::apis::{fundamentals_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match fundamentals_api::get_company_profile(&configuration, "INE669E01016").await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling fundamentals_api::get_company_profile: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling fundamentals_api::get_company_profile: {e}"),
    }
}
```

## Get Key Ratios

Key financial ratios for an ISIN.

```rust
use upstox_client::apis::{fundamentals_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match fundamentals_api::get_key_ratios(&configuration, "INE669E01016").await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling fundamentals_api::get_key_ratios: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling fundamentals_api::get_key_ratios: {e}"),
    }
}
```

## Get Balance Sheet

Balance sheet for an ISIN.

```rust
use upstox_client::apis::{fundamentals_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match fundamentals_api::get_balance_sheet(&configuration, "INE669E01016", None, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling fundamentals_api::get_balance_sheet: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling fundamentals_api::get_balance_sheet: {e}"),
    }
}
```

## Get Income Statement

Income statement for an ISIN.

```rust
use upstox_client::apis::{fundamentals_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match fundamentals_api::get_income_statement(&configuration, "INE669E01016", None, None, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling fundamentals_api::get_income_statement: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling fundamentals_api::get_income_statement: {e}"),
    }
}
```

## Get Cash Flow

Cash flow statement for an ISIN.

```rust
use upstox_client::apis::{fundamentals_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match fundamentals_api::get_cash_flow(&configuration, "INE669E01016", None, None).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling fundamentals_api::get_cash_flow: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling fundamentals_api::get_cash_flow: {e}"),
    }
}
```

## Get Competitors

Peer companies for an instrument key.

```rust
use upstox_client::apis::{fundamentals_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match fundamentals_api::get_competitors(&configuration, "NSE_EQ|INE669E01016").await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling fundamentals_api::get_competitors: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling fundamentals_api::get_competitors: {e}"),
    }
}
```

## Get Corporate Actions

Dividends, splits, bonuses and other corporate actions for an ISIN.

```rust
use upstox_client::apis::{fundamentals_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match fundamentals_api::get_corporate_actions(&configuration, "INE669E01016").await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling fundamentals_api::get_corporate_actions: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling fundamentals_api::get_corporate_actions: {e}"),
    }
}
```

## Get Share Holdings

Shareholding pattern for an ISIN.

```rust
use upstox_client::apis::{fundamentals_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match fundamentals_api::get_share_holdings(&configuration, "INE669E01016").await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling fundamentals_api::get_share_holdings: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling fundamentals_api::get_share_holdings: {e}"),
    }
}
```
