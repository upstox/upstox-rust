## Get payout history

Lists withdrawals from your trading account.

```rust
use upstox_client::apis::{user_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match user_api::get_payout_history(&configuration).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling user_api::get_payout_history: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling user_api::get_payout_history: {e}"),
    }
}
```

## Get payout modes

Lists the payout modes available to you.

```rust
use upstox_client::apis::{user_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match user_api::get_payout_modes(&configuration).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling user_api::get_payout_modes: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling user_api::get_payout_modes: {e}"),
    }
}
```

## Initiate payout

Requests a withdrawal of 1000 via IMPS (moves real funds).

```rust
use upstox_client::apis::{user_api, Error};
use upstox_client::models::InitiatePayoutRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    // mode is one of the values returned by user_api::get_payout_modes (e.g. IMPS)
    let body = InitiatePayoutRequest::new("IMPS".into(), 1000.0);

    match user_api::initiate_payout(&configuration, body).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling user_api::initiate_payout: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling user_api::initiate_payout: {e}"),
    }
}
```

## Modify payout

Changes the amount of a pending withdrawal.

```rust
use upstox_client::apis::{user_api, Error};
use upstox_client::models::ModifyPayoutRequest;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let transaction_id = "{transaction_id}";
    let body = ModifyPayoutRequest::new(2000.0);

    match user_api::modify_payout(&configuration, transaction_id, body).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling user_api::modify_payout: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling user_api::modify_payout: {e}"),
    }
}
```

## Cancel payout

Cancels a pending withdrawal.

```rust
use upstox_client::apis::{user_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let transaction_id = "{transaction_id}";

    match user_api::cancel_payout(&configuration, transaction_id).await {
        Ok(response) if response.data.is_none() => println!("no data returned"),
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling user_api::cancel_payout: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling user_api::cancel_payout: {e}"),
    }
}
```
