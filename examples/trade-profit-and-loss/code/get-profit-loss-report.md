## Get profit loss report for futures and options segment

Trade-wise P&L for F&O, first page of 4 rows.

```rust
use upstox_client::apis::{trade_profit_and_loss_api, Error};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");
    // Financial year is the last 2 digits of both years, e.g. 2324 for 2023-24
    let financial_year = "2324";
    // Dates are dd-mm-yyyy and must fall inside the financial year
    match trade_profit_and_loss_api::get_trade_wise_profit_and_loss_data(&configuration, "FO", financial_year, 1, 4, Some("02-04-2023"), Some("20-03-2024")).await {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(Error::ResponseError(r)) => eprintln!("Exception when calling trade_profit_and_loss_api::get_trade_wise_profit_and_loss_data: HTTP {} {}", r.status, r.content),
        Err(e) => eprintln!("Exception when calling trade_profit_and_loss_api::get_trade_wise_profit_and_loss_data: {e}"),
    }
}
```
