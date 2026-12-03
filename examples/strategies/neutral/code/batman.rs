// Places a Batman (Neutral) options strategy on Nifty 50.
// A double-butterfly strategy combining a call butterfly and a put butterfly around ATM.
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

    // Step 1: Fetch all required instruments
    let atm_call = find_option(&configuration, "CE", "next_week", 0).await;
    println!("ATM call      - Trading symbol : {}", atm_call.trading_symbol);

    let otm1_call = find_option(&configuration, "CE", "next_week", 1).await;
    println!("ATM+1 call    - Trading symbol : {}", otm1_call.trading_symbol);

    let otm2_call = find_option(&configuration, "CE", "next_week", 2).await;
    println!("ATM+2 call    - Trading symbol : {}", otm2_call.trading_symbol);

    let atm_put = find_option(&configuration, "PE", "next_week", 0).await;
    println!("ATM put       - Trading symbol : {}", atm_put.trading_symbol);

    let otm1_put = find_option(&configuration, "PE", "next_week", -1).await;
    println!("ATM-1 put     - Trading symbol : {}", otm1_put.trading_symbol);

    let otm2_put = find_option(&configuration, "PE", "next_week", -2).await;
    println!("ATM-2 put     - Trading symbol : {}", otm2_put.trading_symbol);

    // Step 2: Place all legs
    // Leg 1: Buy ATM call (1x)
    place_order(&configuration, &atm_call, 1, TransactionType::Buy, "ATM call order placed successfully.").await;

    // Leg 2: Sell ATM+1 call (2x)
    place_order(&configuration, &otm1_call, 2, TransactionType::Sell, "ATM+1 call order placed successfully.").await;

    // Leg 3: Buy ATM+2 call (1x)
    place_order(&configuration, &otm2_call, 1, TransactionType::Buy, "ATM+2 call order placed successfully.").await;

    // Leg 4: Buy ATM put (1x)
    place_order(&configuration, &atm_put, 1, TransactionType::Buy, "ATM put order placed successfully.").await;

    // Leg 5: Sell ATM-1 put (2x)
    place_order(&configuration, &otm1_put, 2, TransactionType::Sell, "ATM-1 put order placed successfully.").await;

    // Leg 6: Buy ATM-2 put (1x)
    place_order(&configuration, &otm2_put, 1, TransactionType::Buy, "ATM-2 put order placed successfully.").await;
}
