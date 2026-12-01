// Places a Long Calendar with Calls (Bullish) options strategy on Nifty 50.
// Sells a current-week ATM call and buys a next-week ATM call at the same strike.
use std::{env, process};

use upstox_client::apis::configuration::Configuration;
use upstox_client::apis::{instruments_api, order_v3_api, Error};
use upstox_client::models::place_order_v3_request::{OrderType, Product, TransactionType, Validity};
use upstox_client::models::PlaceOrderV3Request;
use upstox_client::upstox;

/// Index whose options are traded; e.g. "Nifty Bank" or "SENSEX".
const UNDERLYING: &str = "Nifty 50";

/// One option contract picked by `find_option`.
struct Leg {
    instrument_key: String,
    trading_symbol: String,
    lot_size: i64,
}

/// Prints the API error and stops, so no further legs are placed.
fn exit_on_error<T>(call: &str, err: Error<T>) -> ! {
    match err {
        Error::ResponseError(resp) => println!("API error: {call}: HTTP {} {}", resp.status.as_u16(), resp.content),
        other => println!("API error: {call}: {other}"),
    }
    process::exit(1);
}

/// Returns the first `UNDERLYING` option matching the type, expiry and ATM offset.
async fn find_option(configuration: &Configuration, option_type: &str, expiry: &str, atm_offset: i32) -> Leg {
    let resp = instruments_api::search_instrument(
        configuration, UNDERLYING, Some("NSE"), Some("FO"), Some(option_type), Some(expiry), Some(atm_offset), None, None,
    )
    .await
    .unwrap_or_else(|e| exit_on_error("instruments_api::search_instrument", e));
    let Some(data) = resp.data.and_then(|d| d.into_iter().next()) else {
        println!("No {option_type} option found for expiry={expiry} atm_offset={atm_offset}");
        process::exit(1);
    };
    Leg {
        instrument_key: data.instrument_key.unwrap_or_default(),
        trading_symbol: data.trading_symbol.unwrap_or_default(),
        lot_size: data.lot_size.unwrap_or(0),
    }
}

/// Places a MARKET delivery order for lots x lot size of the leg and prints the order ids.
async fn place_order(configuration: &Configuration, leg: &Leg, lots: i32, transaction_type: TransactionType, label: &str) {
    let quantity = leg.lot_size as i32 * lots;
    let mut body = PlaceOrderV3Request::new(
        quantity, Product::D, Validity::Day, 0.0, leg.instrument_key.clone(), OrderType::Market, transaction_type, 0, 0.0, false,
    );
    body.market_protection = Some(-1.0);
    let resp = order_v3_api::place_order(configuration, body, None)
        .await
        .unwrap_or_else(|e| exit_on_error("order_v3_api::place_order", e));
    let order_ids = resp.data.and_then(|d| d.order_ids).unwrap_or_default();
    println!("{label} Order ID: [{}]", order_ids.join(" "));
}

#[tokio::main]
async fn main() {
    let token = match env::var("UPSTOX_ACCESS_TOKEN") {
        Ok(token) if !token.is_empty() => token,
        _ => {
            eprintln!("Set UPSTOX_ACCESS_TOKEN to your Upstox access token");
            process::exit(1);
        }
    };
    let configuration = upstox::client(token);

    // Step 1: Find the near-term ATM call (current week — short leg)
    let near_call = find_option(&configuration, "CE", "current_week", 0).await;
    println!("Near-term call (current week) - Trading symbol : {}", near_call.trading_symbol);
    println!("Near-term call (current week) - Instrument key : {}", near_call.instrument_key);

    // Step 2: Find the far-term ATM call (next week — long leg)
    let far_call = find_option(&configuration, "CE", "next_week", 0).await;
    println!("Far-term call  (next week)    - Trading symbol : {}", far_call.trading_symbol);
    println!("Far-term call  (next week)    - Instrument key : {}", far_call.instrument_key);

    // Step 3: Sell the near-term call
    place_order(&configuration, &near_call, 1, TransactionType::Sell, "Near-term call order placed successfully.").await;

    // Step 4: Buy the far-term call
    place_order(&configuration, &far_call, 1, TransactionType::Buy, "Far-term call order placed successfully.").await;
}
