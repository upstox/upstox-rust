## Get US funds

USD balances available to trade and withdraw.

```rust
use upstox_client::apis::{us_stocks_funds_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match us_stocks_funds_api::get_us_funds(&configuration).await {
        Ok(response) => match response.data {
            Some(data) => {
                println!("available to trade (USD): {:.2}", data.available_to_trade.unwrap_or_default());
                println!("exchange rate: {:.4}", data.exchange_rate.unwrap_or_default());
            }
            None => println!("no data returned"),
        },
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling us_stocks_funds_api::get_us_funds: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling us_stocks_funds_api::get_us_funds: {e}"),
    }
}
```

## Get US holdings

Lists your US stock holdings with P&L.

```rust
use upstox_client::apis::{us_stocks_portfolio_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    match us_stocks_portfolio_api::get_us_holdings(&configuration).await {
        Ok(response) => {
            for holding in response.data.unwrap_or_default() {
                println!("{} {} {:.2}", holding.trading_symbol.unwrap_or_default(), holding.quantity.unwrap_or_default(), holding.pnl.unwrap_or_default());
            }
        }
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling us_stocks_portfolio_api::get_us_holdings: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling us_stocks_portfolio_api::get_us_holdings: {e}"),
    }
}
```
