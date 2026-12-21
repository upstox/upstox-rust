//! Port of the Python SDK's test/sdk_tests/sanity.py: calls the live Upstox API and reports failed checks.
//! Like sanity.py it runs account-changing calls ungated; IPO and payout writes stay off via constants.

mod checks;
mod data_token;

use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use checks::{good, http_status_is, status_of, Runner};
use serde_json::Value;
use upstox_client::apis::configuration::Configuration;
use upstox_client::apis::{
    charge_api, expired_instrument_api, fundamentals_api, history_api, history_v3_api, instruments_api, ipo_api,
    login_api, market_api, market_holidays_and_timings_api, market_quote_api, market_quote_v3_api, mutual_fund_api,
    news_api, options_api, order_api, order_v3_api, portfolio_api, post_trade_api, trade_profit_and_loss_api,
    us_market_holidays_and_timings_api as us_market_api, us_stocks_charges_api, us_stocks_funds_api,
    us_stocks_order_api, us_stocks_portfolio_api, user_api,
};
use upstox_client::models::{self, gtt_rule, GttRule};
use upstox_client::upstox;

// Same switches as sanity.py: IPO apply/cancel blocks funds via UPI, payout writes move real money.
const RUN_DESTRUCTIVE_IPO_TESTS: bool = false;
const RUN_DESTRUCTIVE_PAYOUT_TESTS: bool = false;
/// update_user_ip/update_kill_switch change the account's static IP and kill switch.
const RUN_ACCOUNT_SETTING_TESTS: bool = false;

/// Vodafone Idea, the instrument most Python calls use.
const IDEA_KEY: &str = "NSE_EQ|INE669E01016";
const NIFTY_KEY: &str = "NSE_INDEX|Nifty 50";
/// Python's sanity tag for bulk cancel/exit.
const PYTHON_TAG: &str = "sdk_python_tag";
const ALGO: Option<&str> = Some(data_token::ALGO_NAME);

// Non-existent IDs Python uses for not-found probes.
const MISSING_GTT_MODIFY_ID: &str = "GTT-C2503030018840";
const MISSING_GTT_CANCEL_ID: &str = "GTT-C250303008840";
const MISSING_V3_ORDER_ID: &str = "25030310405859";
const MISSING_V3_CANCEL_ID: &str = "2501211050101";

#[tokio::main]
async fn main() -> ExitCode {
    let token = data_token::access_token();
    if token.is_empty() {
        println!("no access token: set UPSTOX_ACCESS_TOKEN, or ACCESS_TOKEN in test/sdk_tests/data_token.rs (never commit it)");
        return ExitCode::FAILURE;
    }
    let c = upstox::client(token);
    let r = &mut Runner::default();

    // Same order as sanity.py.
    user(r, &c).await;
    charge(r, &c).await;
    orders(r, &c).await;
    portfolio(r, &c).await;
    profit_and_loss(r, &c).await;
    history(r, &c).await;
    market_quote(r, &c).await;
    market_timings(r, &c).await;
    order_v3(r, &c).await;
    options(r, &c).await;
    login_token(r, &c).await;
    post_trade(r, &c).await;
    mtf_positions(r, &c).await;
    history_v3(r, &c).await;
    market_quote_v3(r, &c).await;
    expired_instruments(r, &c).await;
    algo_name(r, &c).await;
    instruments(r, &c).await;
    news(r, &c).await;
    news_models(r);
    indie_token(r, &c).await;
    mutual_funds(r, &c).await;
    mutual_fund_models(r);
    payments(r, &c).await;
    payment_models(r);
    fundamentals(r, &c).await;
    market_analytics(r, &c).await;
    fundamentals_models(r);
    ipo(r, &c).await;
    smartlist(r, &c).await;
    payout(r, &c).await;
    us_stocks(r, &c).await;
    new_models(r);
    logout(r, &c).await;

    if r.finish() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// Mirrors Python's is_within_market_hours (09:00-15:30), in IST.
fn in_market_hours() -> bool {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let minute = (secs + 5 * 3600 + 1800) % 86_400 / 60;
    (9 * 60..=15 * 60 + 30).contains(&minute)
}

/// Today's date in IST as YYYY-MM-DD.
fn today_ist() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    // Days since 1970-01-01 to a civil date (Howard Hinnant's days_from_civil inverse)
    let z = ((secs + 5 * 3600 + 1800) / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Nearest NIFTY option expiry on or after today, from the live option contracts.
/// The last complete April-March financial year; the API only accepts a range inside one recent year.
fn last_financial_year(today: &str) -> (String, String) {
    let year: i32 = today[..4].parse().unwrap_or(2026);
    let month: u32 = today[5..7].parse().unwrap_or(1);
    let end = if month >= 4 { year } else { year - 1 };
    (format!("{}-04-01", end - 1), format!("{end}-03-31"))
}

async fn nearest_nifty_expiry(c: &Configuration, today: &str) -> Option<String> {
    let contracts = options_api::get_option_contracts(c, NIFTY_KEY, None).await.ok()?.data?;
    contracts.into_iter().filter_map(|i| i.expiry).filter(|e| e.as_str() >= today).min()
}

// ---- request bodies ----------------------------------------------------------

/// Python's v2 AMO limit order on NSE_EQ|INE528G01035.
fn place_order_body() -> models::PlaceOrderRequest {
    use models::place_order_request::{OrderType, Product, TransactionType, Validity};
    models::PlaceOrderRequest {
        tag: Some("string".into()),
        ..models::PlaceOrderRequest::new(1, Product::D, Validity::Day, 5.0, "NSE_EQ|INE528G01035".into(),
                                         OrderType::Limit, TransactionType::Buy, 0, 0.0, true)
    }
}

/// Python's LIMIT/DAY modify body.
fn modify_body(quantity: i32, price: f64, order_id: &str) -> models::ModifyOrderRequest {
    use models::modify_order_request::{OrderType, Validity};
    models::ModifyOrderRequest {
        quantity: Some(quantity),
        disclosed_quantity: Some(0),
        ..models::ModifyOrderRequest::new(Validity::Day, price, order_id.into(), OrderType::Limit, 0.0)
    }
}

/// Python's two-leg Vodafone Idea AMO basket; first_price is leg 1's limit price.
fn multi_order_body(first_price: f64) -> Vec<models::MultiOrderRequest> {
    use models::multi_order_request::{OrderType, Product, TransactionType, Validity};
    let leg = |product, price, tag: &str, correlation_id: &str| models::MultiOrderRequest {
        tag: Some(tag.into()),
        ..models::MultiOrderRequest::new(1, product, Validity::Day, price, false, IDEA_KEY.into(), OrderType::Limit,
                                         TransactionType::Buy, 0, 0.0, true, correlation_id.into())
    };
    vec![leg(Product::I, first_price, "kg_python_sdk", "1"), leg(Product::D, 8.9, "kg_python_sdk1", "2")]
}

/// Python's v3 AMO limit order on Vodafone Idea.
fn place_v3_body() -> models::PlaceOrderV3Request {
    use models::place_order_v3_request::{OrderType, Product, TransactionType, Validity};
    models::PlaceOrderV3Request {
        tag: Some("string".into()),
        slice: Some(true),
        ..models::PlaceOrderV3Request::new(1, Product::D, Validity::Day, 9.12, IDEA_KEY.into(), OrderType::Limit,
                                           TransactionType::Buy, 0, 0.0, true)
    }
}

/// Python's three-leg GTT on Vodafone Idea with the given entry trigger.
fn gtt_body(entry_type: gtt_rule::TriggerType, entry: f64) -> models::GttPlaceOrderRequest {
    use gtt_rule::{Strategy, TriggerType};
    use models::gtt_place_order_request::{Product, TransactionType, Type};
    let rules = vec![
        GttRule::new(Strategy::Entry, entry_type, entry),
        GttRule::new(Strategy::Target, TriggerType::Immediate, 9.0),
        GttRule::new(Strategy::Stoploss, TriggerType::Immediate, 5.0),
    ];
    models::GttPlaceOrderRequest::new(Type::Multiple, 1, Product::D, rules, IDEA_KEY.into(), TransactionType::Buy)
}

/// Python's entry/target/trailing-stop rules for the MTF GTT.
fn tsl_rules() -> Vec<GttRule> {
    use gtt_rule::{Strategy, TriggerType};
    vec![
        GttRule::new(Strategy::Entry, TriggerType::Below, 60.0),
        GttRule::new(Strategy::Target, TriggerType::Immediate, 90.0),
        GttRule { trailing_gap: Some(3.0), ..GttRule::new(Strategy::Stoploss, TriggerType::Immediate, 50.0) },
    ]
}

/// Python's trailing-stop MTF GTT on NSE_EQ|INE584A01023.
fn tsl_gtt_body() -> models::GttPlaceOrderRequest {
    use models::gtt_place_order_request::{Product, TransactionType, Type};
    models::GttPlaceOrderRequest::new(Type::Multiple, 1, Product::Mtf, tsl_rules(), "NSE_EQ|INE584A01023".into(),
                                      TransactionType::Buy)
}

fn missing_gtt_modify() -> models::GttModifyOrderRequest {
    use models::gtt_modify_order_request::Type;
    models::GttModifyOrderRequest::new(Type::Multiple, 2, tsl_rules(), MISSING_GTT_MODIFY_ID.into())
}

fn missing_gtt_cancel() -> models::GttCancelOrderRequest {
    models::GttCancelOrderRequest::new(MISSING_GTT_CANCEL_ID.into())
}

fn us_estimate_body() -> models::UsOrderEstimateRequest {
    use models::us_order_estimate_request::{OrderType, TransactionType};
    models::UsOrderEstimateRequest::new(1.0, "US_EQ|COUR".into(), TransactionType::Buy, OrderType::Market)
}

// ---- sections, in sanity.py order --------------------------------------------

/// UserApi block: profile, funds, static IPs and kill switch.
async fn user(r: &mut Runner, c: &Configuration) {
    r.ok(&user_api::get_profile(c).await,
         "Exception when calling UserApi->get_user_fund_margin", "error in get profile API");
    r.ok(&user_api::get_user_fund_margin(c, None).await,
         "Exception when calling UserApi->get_user_fund_margin", "Wrong response from get funds and margin");
    r.ok(&user_api::get_user_fund_margin_v3(c).await,
         "Exception when calling UserApi->get_user_fund_margin_v3", "Wrong response from get_user_fund_margin_v3");
    r.ok(&user_api::get_user_ips(c).await,
         "Exception when calling UserApi->get_user_ips", "Wrong response from get_user_ips");

    r.ok(&user_api::get_kill_switch(c).await,
         "Exception when calling UserApi->get_kill_switch", "Wrong response from get_kill_switch");

    if !RUN_ACCOUNT_SETTING_TESTS {
        return;
    }
    let ip = models::UpdateUserIpRequest { primary_ip: Some("1.2.3.4".into()), ..Default::default() };
    r.expect_ok(&user_api::update_user_ip(c, ip).await, "update_user_ip giving wrong response",
                "Wrong response from update_user_ip", &["UDAPI100068", "UDAPI100069", "UDAPI1182"]);

    use models::kill_switch_segment_update_request::{Action, Segment};
    let segments = vec![models::KillSwitchSegmentUpdateRequest::new(Segment::NseEq, Action::Disable)];
    r.ok(&user_api::update_kill_switch(c, segments).await,
         "Exception when calling UserApi->update_kill_switch", "Wrong response from update_kill_switch");
}

/// ChargeApi block: brokerage and margin.
async fn charge(r: &mut Runner, c: &Configuration) {
    r.check(&charge_api::get_brokerage(c, IDEA_KEY, 10, "D", "BUY", 13.4).await,
            |b| good(b) && b.data.as_ref().is_some_and(|d| d.charges.is_some()),
            "Exception when calling ChargeApi->get_brokerage", "Brokerage giving wrong response");

    let margin = models::MarginRequest::new(vec![
        models::Instrument::new("NSE_EQ|INE528G01035".into(), 12, "D".into(), "BUY".into()),
        models::Instrument::new("NSE_EQ|INE002A01018".into(), 1, "D".into(), "BUY".into()),
    ]);
    r.ok(&charge_api::post_margin(c, margin).await, "Exception when calling Margin API", "error in margin api");
}

/// OrderApi (v2) block.
async fn orders(r: &mut Runner, c: &Configuration) {
    let placed = order_api::place_order(c, place_order_body(), ALGO).await;
    r.checks += 1;
    match &placed {
        Ok(p) if in_market_hours() && !good(p) => r.fail("error in place order"),
        Ok(_) => {}
        // Python tolerates a 400 only inside market hours
        Err(e) if http_status_is(e, 400) && in_market_hours() => {}
        Err(e) => r.fail_call("exception in place order", e),
    }

    r.expect(&order_api::modify_order(c, modify_body(7, 0.0, "231222010275930"), ALGO).await,
             "modify order giving wrong response", &["UDAPI100010"]);
    r.expect(&order_api::cancel_multi_order(c, Some(PYTHON_TAG), None, ALGO).await,
             "cancel multi giving wrong response", &["UDAPI1109"]);
    r.expect(&order_api::exit_positions(c, Some(PYTHON_TAG), None, ALGO).await,
             "exit position giving wrong response", &["UDAPI1111", "UDAPI1113"]);
    r.show(&order_api::place_multi_order(c, multi_order_body(5.0), None, ALGO).await,
           "multi_order=>  ", "Exception when calling OrderApi->multi_place_order", true);
    r.expect(&order_api::get_order_status(c, Some("240925010636040")).await,
             "order details giving wrong response", &["UDAPI100010"]);
    r.expect(&order_api::cancel_order(c, "231221011081579", ALGO).await,
             "cancel order giving wrong response", &["UDAPI100010"]);
    r.ok(&order_api::get_order_book(c).await,
         "Exception when calling OrderApi->get_order_book", "get order book giving invalid data");
    r.expect(&order_api::get_order_details(c, Some("240112010371054"), None).await,
             "get order details giving wrong response", &["UDAPI100010"]);
    // Python reuses the order book message for both trade calls
    r.ok(&order_api::get_trade_history(c).await,
         "Exception when calling OrderApi->get_trade_history", "get order book giving invalid data");
    r.ok(&order_api::get_trades_by_order(c, "240112010371054").await,
         "Exception when calling OrderApi->get_trades_by_order", "get order book giving invalid data");
}

/// PortfolioApi block: convert positions, holdings, positions.
async fn portfolio(r: &mut Runner, c: &Configuration) {
    use models::convert_position_request::{NewProduct, OldProduct, TransactionType};
    let convert = models::ConvertPositionRequest::new("NSE_EQ|INE528G01035".into(), NewProduct::D, OldProduct::I,
                                                      TransactionType::Buy, 1);
    r.expect(&portfolio_api::convert_positions(c, convert).await, "convert position giving error", &["UDAPI1035"]);
    r.ok(&portfolio_api::get_holdings(c).await, "Exception when holding api", "get holding giving wrong response");
    r.ok(&portfolio_api::get_positions(c).await, "Exception when calling position", "get position giving wrong response");
}

/// TradeProfitAndLossApi block for FY 2023-24.
async fn profit_and_loss(r: &mut Runner, c: &Configuration) {
    let exc = "Exception when calling TradeProfitAndLossApi->get_trade_wise_profit_and_loss_data";
    let (from, to) = (Some("02-04-2023"), Some("20-03-2024"));
    r.ok(&trade_profit_and_loss_api::get_trade_wise_profit_and_loss_meta_data(c, "EQ", "2324", from, to).await,
         exc, "get report meta data giving wrong response");
    r.ok(&trade_profit_and_loss_api::get_trade_wise_profit_and_loss_data(c, "EQ", "2324", 1, 4, from, to).await,
         exc, "get profit loss report data giving wrong response");
    r.ok(&trade_profit_and_loss_api::get_profit_and_loss_charges(c, "EQ", "2324", from, to).await,
         exc, "get trade charges giving wrong response");
}

/// HistoryApi (v2) block.
async fn history(r: &mut Runner, c: &Configuration) {
    let exc = "Exception when calling HistoryApi->get_historical_candle_data";
    r.ok(&history_api::get_historical_candle_data_range(c, IDEA_KEY, "1minute", "2023-11-13", "2023-11-12").await,
         exc, "historical api not giving success");
    r.ok(&history_api::get_intra_day_candle_data(c, IDEA_KEY, "1minute").await,
         exc, "historical intraday api not giving success");
}

/// MarketQuoteApi (v2) block; Python passes the key as "symbol".
async fn market_quote(r: &mut Runner, c: &Configuration) {
    let exc = "Exception when calling MarketQuoteApi->get_full_market_quote";
    r.ok(&market_quote_api::get_full_market_quote(c, Some(IDEA_KEY), None).await,
         exc, "market quotes full api not giving success");
    r.ok(&market_quote_api::ltp(c, Some(IDEA_KEY), None).await, exc, "market quotes ltp api not giving success");
    r.ok(&market_quote_api::get_market_quote_ohlc(c, "1d", Some(IDEA_KEY), None).await,
         exc, "market quotes ohlc api not giving success");
}

/// MarketHolidaysAndTimingsApi block.
async fn market_timings(r: &mut Runner, c: &Configuration) {
    let exc = "Exception when calling MarketHolidaysAndTimingsApi";
    r.ok(&market_holidays_and_timings_api::get_holidays(c).await, exc, "error in get holidays");
    r.ok(&market_holidays_and_timings_api::get_holiday(c, "2024-01-22").await, exc, "error in get holiday on a date");
    r.ok(&market_holidays_and_timings_api::get_exchange_timings(c, "2024-01-22").await, exc, "error get exchange timings");
    r.ok(&market_holidays_and_timings_api::get_market_status(c, "NSE").await, exc, "error get market status");
}

/// OrderApiV3 block: GTT orders and v3 place/modify/cancel.
async fn order_v3(r: &mut Runner, c: &Configuration) {
    use gtt_rule::TriggerType;
    r.show(&order_v3_api::place_gtt_order(c, gtt_body(TriggerType::Above, 7.0), None, ALGO).await,
           " gtt_order => ", "Exception when calling OrderApi->gtt_place_order", true);
    r.show(&order_v3_api::place_gtt_order(c, tsl_gtt_body(), None, ALGO).await,
           " tsl gtt_order => ", "Exception when calling OrderApi->place_order", true);
    r.expect(&order_v3_api::modify_gtt_order(c, missing_gtt_modify(), None, ALGO).await,
             "modify gtt giving error", &["UDAPI100010"]);
    r.expect(&order_v3_api::cancel_gtt_order(c, missing_gtt_cancel(), None, ALGO).await,
             "cancel gtt giving error", &["UDAPI100010"]);
    // Python's message here really is "get_option_contracts giving error"
    r.ok(&order_v3_api::get_gtt_order_details(c, Some("GTT-C25030300128840")).await,
         "Exception when calling OrderApi->get_gtt_order_details", "get_option_contracts giving error");
    r.show(&order_v3_api::place_order(c, place_v3_body(), ALGO).await,
           "place order v3 => ", "Exception when calling OrderApi->place_orderV3", true);
    r.expect(&order_v3_api::modify_order(c, modify_body(1, 9.12, MISSING_V3_ORDER_ID), ALGO).await,
             "modify v3 giving error", &["UDAPI100010"]);
    r.expect(&order_v3_api::cancel_order(c, MISSING_V3_CANCEL_ID, ALGO).await, "cancel v3 giving error", &["UDAPI100010"]);
}

/// OptionsApi block.
async fn options(r: &mut Runner, c: &Configuration) {
    let exc = "Exception when calling MarketHolidaysAndTimingsApi";
    r.ok(&options_api::get_option_contracts(c, NIFTY_KEY, None).await, exc, "get_option_contracts giving error");
    r.ok(&options_api::get_put_call_option_chain(c, NIFTY_KEY, "2024-03-21").await,
         exc, "get_put_call_option_chain giving error");
}

/// LoginApi.token probe with placeholder credentials; Python's message really is "convert position giving error".
async fn login_token(r: &mut Runner, c: &Configuration) {
    let res = login_api::token(c, "{your_auth_code}", "{your_client_id}", "{your_client_secret}",
                               "{your_redirect_url}", "grant_type_example", None).await;
    r.expect(&res, "convert position giving error", &["UDAPI100069"]);
}

/// PostTradeApi call.
async fn post_trade(r: &mut Runner, c: &Configuration) {
    let (start, end) = last_financial_year(&today_ist());
    r.ok(&post_trade_api::get_trades_by_date_range(c, &start, &end, 1, 1000, None).await,
         "Exception when calling PostTrade api", "error in post trade api");
}

/// get_mtf_positions call.
async fn mtf_positions(r: &mut Runner, c: &Configuration) {
    r.ok(&portfolio_api::get_mtf_positions(c).await,
         "Exception when calling mtf positions", "error in get mtf positions api");
}

/// HistoryV3Api block.
async fn history_v3(r: &mut Runner, c: &Configuration) {
    let exc = "Exception when calling historical v3 api";
    r.ok(&history_v3_api::get_historical_candle_data(c, IDEA_KEY, "minutes", 1, "2025-01-02").await,
         exc, "error in get_historical_candle_data api");
    r.ok(&history_v3_api::get_historical_candle_data_range(c, IDEA_KEY, "minutes", 1, "2025-01-02", "2025-01-02").await,
         exc, "error in get_historical_candle_data1 api");
    r.ok(&history_v3_api::get_intra_day_candle_data(c, IDEA_KEY, "minutes", 1).await,
         exc, "error in get_intra_day_candle_data api");
}

/// MarketQuoteV3Api block; Python reuses the ohlc message for option greeks.
async fn market_quote_v3(r: &mut Runner, c: &Configuration) {
    let exc = "Exception when calling market quote v3 api";
    r.ok(&market_quote_v3_api::get_market_quote_ohlc(c, "I1", Some(IDEA_KEY)).await,
         exc, "error in get_market_quote_ohlc api");
    r.ok(&market_quote_v3_api::get_market_quote_option_greek(c, Some("NSE_FO|38604,NSE_FO|49210")).await,
         exc, "error in get_market_quote_ohlc api");
    r.ok(&market_quote_v3_api::get_ltp(c, Some(IDEA_KEY)).await, exc, "error in get_ltp api");
}

/// ExpiredInstrumentApi block.
async fn expired_instruments(r: &mut Runner, c: &Configuration) {
    let exc = "Exception when calling expired instrument v3 api";
    r.ok(&expired_instrument_api::get_expiries(c, NIFTY_KEY).await, exc, "error in get_expiries");
    r.ok(&expired_instrument_api::get_expired_option_contracts(c, NIFTY_KEY, "2025-04-30").await,
         exc, "error in get_expired_option_contracts");
    r.ok(&expired_instrument_api::get_expired_future_contracts(c, NIFTY_KEY, "2025-04-24").await,
         exc, "error in get_expired_future_contracts");
    r.ok(&expired_instrument_api::get_expired_historical_candle_data(c, "NSE_FO|54452|24-04-2025", "1minute",
                                                                     "2025-04-24", "2025-04-24").await,
         exc, "error in get_expired_historical_candle_data");
}

/// "ALGO ID TESTS" block: every order write again, with X-Algo-Name.
async fn algo_name(r: &mut Runner, c: &Configuration) {
    println!("\n=== Starting Algo ID Tests ===");
    println!("\n--- OrderApi (V2) Tests with algo_name ---");

    let placed = order_api::place_order(c, place_order_body(), ALGO).await;
    let market = in_market_hours();
    r.checks += 1;
    match &placed {
        Ok(_) if !market => println!("[ok] place_order V2 with algo_name: Called successfully (outside market hours)"),
        Ok(p) if !good(p) => r.fail("error in place order with algo_name"),
        Ok(_) => println!("[ok] place_order V2 with algo_name: Success"),
        Err(e) if http_status_is(e, 400) && !market => {
            println!("[ok] place_order V2 with algo_name: Expected exception outside market hours")
        }
        Err(e) => r.fail_call("exception in place order with algo_name", e),
    }

    r.expect_algo(&order_api::modify_order(c, modify_body(2, 5.0, "231222010275930"), ALGO).await,
                  "modify_order V2 with algo_name", "modify order with algo_name giving wrong response", &["UDAPI100010"]);
    r.expect_algo(&order_api::cancel_multi_order(c, Some(PYTHON_TAG), None, ALGO).await,
                  "cancel_multi_order V2 with algo_name", "cancel multi with algo_name giving wrong response", &["UDAPI1109"]);
    r.expect_algo(&order_api::exit_positions(c, Some(PYTHON_TAG), None, ALGO).await,
                  "exit_positions V2 with algo_name", "exit position with algo_name giving wrong response",
                  &["UDAPI1111", "UDAPI1113"]);
    r.show(&order_api::place_multi_order(c, multi_order_body(4.0), None, ALGO).await,
           "[ok] place_multi_order V2 with algo_name: Success - ",
           "[ok] place_multi_order V2 with algo_name: Exception handled", false);
    r.expect_algo(&order_api::cancel_order(c, "231221011081579", ALGO).await, "cancel_order V2 with algo_name",
                  "cancel order V2 with algo_name giving wrong response", &["UDAPI100010"]);

    println!("\n--- OrderApiV3 Tests with algo_name ---");

    r.show(&order_v3_api::place_order(c, place_v3_body(), ALGO).await,
           "[ok] place_order V3 with algo_name: Success - ", "[ok] place_order V3 with algo_name: Exception handled", false);
    r.expect_algo(&order_v3_api::modify_order(c, modify_body(1, 9.12, MISSING_V3_ORDER_ID), ALGO).await,
                  "modify_order V3 with algo_name", "modify V3 with algo_name giving error", &["UDAPI100010"]);
    r.expect_algo(&order_v3_api::cancel_order(c, MISSING_V3_CANCEL_ID, ALGO).await,
                  "cancel_order V3 with algo_name", "cancel V3 with algo_name giving error", &["UDAPI100010"]);

    println!("\n--- GTT Tests with algo_name ---");

    r.show(&order_v3_api::place_gtt_order(c, gtt_body(gtt_rule::TriggerType::Below, 6.0), None, ALGO).await,
           "[ok] place_gtt_order with algo_name: Success - ", "[ok] place_gtt_order with algo_name: Exception handled", false);
    r.show(&order_v3_api::place_gtt_order(c, tsl_gtt_body(), None, ALGO).await,
           "[ok] place_gtt_order (TSL) with algo_name: Success - ",
           "[ok] place_gtt_order (TSL) with algo_name: Exception handled", false);
    r.expect_algo(&order_v3_api::modify_gtt_order(c, missing_gtt_modify(), None, ALGO).await,
                  "modify_gtt_order with algo_name", "modify gtt with algo_name giving error", &["UDAPI100010"]);
    r.expect_algo(&order_v3_api::cancel_gtt_order(c, missing_gtt_cancel(), None, ALGO).await,
                  "cancel_gtt_order with algo_name", "cancel gtt with algo_name giving error", &["UDAPI100010"]);

    println!("\n=== Algo ID Tests Complete ===");
    println!("All 12 APIs tested with algo_name parameter successfully!");
}

/// InstrumentsApi.search_instrument block.
async fn instruments(r: &mut Runner, c: &Configuration) {
    let exc = "Exception when calling InstrumentsApi->search_instrument";
    r.ok(&instruments_api::search_instrument(c, "Nifty 50", None, None, None, None, None, None, None).await,
         exc, "error in search_instrument basic query");
    r.ok(&instruments_api::search_instrument(c, "Reliance", Some("NSE"), None, None, None, None, None, None).await,
         &format!("{exc} with exchange"), "error in search_instrument with exchange filter");
    r.ok(&instruments_api::search_instrument(c, "TCS", None, Some("EQ"), None, None, None, None, None).await,
         &format!("{exc} with segment"), "error in search_instrument with segment filter");
    r.ok(&instruments_api::search_instrument(c, "Nifty", None, None, Some("INDEX"), None, None, None, None).await,
         &format!("{exc} with instrument_types"), "error in search_instrument with instrument type filter");
    r.ok(&instruments_api::search_instrument(c, "HDFC", None, None, None, None, None, Some(1), Some(5)).await,
         &format!("{exc} with pagination"), "error in search_instrument with pagination");
}

/// NewsApi block.
async fn news(r: &mut Runner, c: &Configuration) {
    r.ok(&news_api::get_news(c, "instrument_keys", Some(IDEA_KEY), None, None).await,
         "Exception when calling NewsApi->get_news with instrument_keys", "error in get_news with instrument_keys category");
    r.ok(&news_api::get_news(c, "positions", None, None, None).await,
         "Exception when calling NewsApi->get_news with positions", "error in get_news with positions category");
    r.ok(&news_api::get_news(c, "holdings", None, None, None).await,
         "Exception when calling NewsApi->get_news with holdings", "error in get_news with holdings category");
    r.ok(&news_api::get_news(c, "instrument_keys", Some("NSE_EQ|INE040A01034"), Some(1), Some(5)).await,
         "Exception when calling NewsApi->get_news with pagination", "error in get_news with pagination");
}

/// NewsItemData / GetNewsResponse field checks.
fn news_models(r: &mut Runner) {
    let item = models::NewsItemData {
        heading: Some("Test heading".into()),
        summary: Some("Test summary".into()),
        thumbnail: Some("https://example.com/thumb.jpg".into()),
        article_link: Some("https://example.com/article".into()),
        // Rust's published_time is epoch millis; this is 2026-04-20T10:00:00Z
        published_time: Some(1_776_679_200_000),
    };
    r.model(item.heading.as_deref() == Some("Test heading"), "error: NewsItemData heading field not set correctly");
    r.model(item.summary.as_deref() == Some("Test summary"), "error: NewsItemData summary field not set correctly");
    r.model(item.article_link.as_deref() == Some("https://example.com/article"),
            "error: NewsItemData article_link field not set correctly");

    // data is a map keyed by instrument, as the API returns it
    let resp = models::GetNewsResponse {
        status: Some(models::get_news_response::Status::Success),
        data: Some([(IDEA_KEY.to_owned(), vec![item])].into()),
        ..Default::default()
    };
    r.model(status_of(&resp) == "success", "error: GetNewsResponse status field not set correctly");

    // Python only instantiates these two, without a check
    let _ = (models::NewsResponseMetaData::new(), models::NewsResponsePageData::new());
}

/// init_token_request_for_indie_user probe with a fake client id.
async fn indie_token(r: &mut Runner, c: &Configuration) {
    let body = models::IndieUserTokenRequest { client_secret: Some("9rmbdvjsb".into()), ..Default::default() };
    r.expect(&login_api::init_token_request_for_indie_user(c, "fd33050-ac87-4ecb-b4e1-4ec994c70c32", body).await,
             "indie token request giving error", &["UDAPI100069"]);
}

/// MutualFundApi block.
async fn mutual_funds(r: &mut Runner, c: &Configuration) {
    r.ok(&mutual_fund_api::get_mutual_fund_holdings(c).await,
         "Exception when calling MutualFundApi->get_mutual_fund_holdings", "error in get_mutual_fund_holdings");
    r.ok(&mutual_fund_api::get_mutual_fund_orders(c, None, None, None, None).await,
         "Exception when calling MutualFundApi->get_mutual_fund_orders", "error in get_mutual_fund_orders");
    r.ok(&mutual_fund_api::get_mutual_fund_orders(c, Some("COMPLETED"), Some("BUY"), Some(1), Some(10)).await,
         "Exception when calling MutualFundApi->get_mutual_fund_orders (filtered)",
         "error in get_mutual_fund_orders with filters");
    r.expect_ok(&mutual_fund_api::get_mutual_fund_order(c, "MF-ORDER-001").await,
                "get_mutual_fund_order giving wrong error response", "error in get_mutual_fund_order",
                &["UDAPI100010", "UDAPI100050", "UDAPI100500"]);
    r.ok(&mutual_fund_api::get_mutual_fund_sips(c, None, None).await,
         "Exception when calling MutualFundApi->get_mutual_fund_sips", "error in get_mutual_fund_sips");
    r.ok(&mutual_fund_api::get_mutual_fund_sips(c, Some(1), Some(10)).await,
         "Exception when calling MutualFundApi->get_mutual_fund_sips (paginated)",
         "error in get_mutual_fund_sips with pagination");
}

/// Mutual fund model instantiation checks.
fn mutual_fund_models(r: &mut Runner) {
    r.instantiate::<models::MutualFundHoldingData>("error: MutualFundHoldingData instantiation failed");
    r.instantiate::<models::MutualFundMetaData>("error: MutualFundMetaData instantiation failed");
    r.instantiate::<models::MutualFundOrderData>("error: MutualFundOrderData instantiation failed");
    r.instantiate::<models::MutualFundSipData>("error: MutualFundSipData instantiation failed");
    r.instantiate::<models::FamilyMemberData>("error: FamilyMemberData instantiation failed");
    r.instantiate::<models::Pagination>("error: Pagination instantiation failed");
    r.instantiate::<models::GetMutualFundHoldingsResponse>("error: GetMutualFundHoldingsResponse instantiation failed");
    r.instantiate::<models::GetMutualFundOrdersResponse>("error: GetMutualFundOrdersResponse instantiation failed");
    r.instantiate::<models::GetMutualFundOrderDetailsResponse>(
        "error: GetMutualFundOrderDetailsResponse instantiation failed");
    r.instantiate::<models::GetMutualFundSipsResponse>("error: GetMutualFundSipsResponse instantiation failed");
}

/// Pay-in/pay-out history block.
async fn payments(r: &mut Runner, c: &Configuration) {
    r.ok(&user_api::get_payin_history(c).await,
         "Exception when calling UserApi->get_payin_history", "error in get_payin_history");
    r.ok(&user_api::get_payout_history(c).await,
         "Exception when calling UserApi->get_payout_history", "error in get_payout_history");
}

/// PaymentHistoryData / PaymentHistoryResponse checks.
fn payment_models(r: &mut Runner) {
    r.instantiate::<models::PaymentHistoryData>("error: PaymentHistoryData instantiation failed");

    let data = models::PaymentHistoryData {
        amount: Some(1000.0),
        mode: Some("NEFT".into()),
        status: Some("SUCCESS".into()),
        last_updated_at: Some("2026-05-04T10:00:00Z".into()),
        bank_name: Some("Test Bank".into()),
        transaction_id: Some("TXN123456".into()),
        total_charges: Some(0.0),
        charges_category: Some("PAYIN".into()),
        ..Default::default()
    };
    r.model(data.amount == Some(1000.0), "error: PaymentHistoryData amount field not set correctly");
    r.model(data.mode.as_deref() == Some("NEFT"), "error: PaymentHistoryData mode field not set correctly");
    r.model(data.transaction_id.as_deref() == Some("TXN123456"),
            "error: PaymentHistoryData transaction_id field not set correctly");

    r.instantiate::<models::PaymentHistoryResponse>("error: PaymentHistoryResponse instantiation failed");

    let resp = models::PaymentHistoryResponse {
        status: Some(models::payment_history_response::Status::Success),
        data: Some(vec![data]),
    };
    r.model(status_of(&resp) == "success", "error: PaymentHistoryResponse status field not set correctly");
}

/// FundamentalsApi block for Vodafone Idea.
async fn fundamentals(r: &mut Runner, c: &Configuration) {
    let isin = "INE669E01016";
    r.ok(&fundamentals_api::get_company_profile(c, isin).await,
         "Exception when calling FundamentalsApi->get_company_profile",
         "FundamentalsApi->get_company_profile not returning success");
    r.ok(&fundamentals_api::get_key_ratios(c, isin).await,
         "Exception when calling FundamentalsApi->get_key_ratios", "FundamentalsApi->get_key_ratios not returning success");
    r.ok(&fundamentals_api::get_balance_sheet(c, isin, None, None).await,
         "Exception when calling FundamentalsApi->get_balance_sheet",
         "FundamentalsApi->get_balance_sheet not returning success");
    r.ok(&fundamentals_api::get_income_statement(c, isin, None, None, None).await,
         "Exception when calling FundamentalsApi->get_income_statement",
         "FundamentalsApi->get_income_statement not returning success");
    r.ok(&fundamentals_api::get_cash_flow(c, isin, None, None).await,
         "Exception when calling FundamentalsApi->get_cash_flow", "FundamentalsApi->get_cash_flow not returning success");
    r.ok(&fundamentals_api::get_competitors(c, IDEA_KEY).await,
         "Exception when calling FundamentalsApi->get_competitors", "FundamentalsApi->get_competitors not returning success");
    r.ok(&fundamentals_api::get_corporate_actions(c, isin).await,
         "Exception when calling FundamentalsApi->get_corporate_actions",
         "FundamentalsApi->get_corporate_actions not returning success");
    r.ok(&fundamentals_api::get_share_holdings(c, isin).await,
         "Exception when calling FundamentalsApi->get_share_holdings",
         "FundamentalsApi->get_share_holdings not returning success");
}

/// MarketApi analytics block (OI, PCR, max pain, FII/DII).
async fn market_analytics(r: &mut Runner, c: &Configuration) {
    // Python's fixed dates go stale (success with null data); use the live nearest expiry instead
    let date = &today_ist();
    let expiry = nearest_nifty_expiry(c, date).await;
    r.model(expiry.is_some(), "MarketApi analytics: no upcoming NIFTY expiry from get_option_contracts");
    let Some(expiry) = &expiry else { return };
    r.ok(&market_api::get_oi_data(c, NIFTY_KEY, expiry, date).await,
         "Exception when calling MarketApi->get_oi_data", "MarketApi->get_oi_data not returning success");
    r.ok(&market_api::get_change_oi_data(c, NIFTY_KEY, expiry, date, 5).await,
         "Exception when calling MarketApi->get_change_oi_data", "MarketApi->get_change_oi_data not returning success");
    r.ok(&market_api::get_pcr_data(c, NIFTY_KEY, expiry, date, 30).await,
         "Exception when calling MarketApi->get_pcr_data", "MarketApi->get_pcr_data not returning success");
    r.ok(&market_api::get_max_pain_data(c, NIFTY_KEY, expiry, date, 30).await,
         "Exception when calling MarketApi->get_max_pain_data", "MarketApi->get_max_pain_data not returning success");
    r.ok(&market_api::get_fii_data(c, "NSE_EQ|CASH", "1D", None).await,
         "Exception when calling MarketApi->get_fii_data", "MarketApi->get_fii_data not returning success");
    r.ok(&market_api::get_dii_data(c, "NSE_EQ|CASH", "1D", None).await,
         "Exception when calling MarketApi->get_dii_data", "MarketApi->get_dii_data not returning success");
}

/// fundamentals-market-data model checks, in Python's order.
fn fundamentals_models(r: &mut Runner) {
    use models::*;
    r.instantiate::<AnalyticsResponse>("error: AnalyticsResponse instantiation failed");
    r.status_model::<AnalyticsResponse>("error: AnalyticsResponse status field not set correctly");
    r.instantiate::<BalanceSheetData>("error: BalanceSheetData instantiation failed");
    r.instantiate::<BalanceSheetHistoryItem>("error: BalanceSheetHistoryItem instantiation failed");
    r.status_model::<BalanceSheetResponse>("error: BalanceSheetResponse status field not set correctly");
    r.instantiate::<CashFlowData>("error: CashFlowData instantiation failed");
    r.instantiate::<CashFlowEntry>("error: CashFlowEntry instantiation failed");
    r.status_model::<CashFlowResponse>("error: CashFlowResponse status field not set correctly");
    r.instantiate::<CompanyProfileData>("error: CompanyProfileData instantiation failed");
    r.status_model::<CompanyProfileResponse>("error: CompanyProfileResponse status field not set correctly");
    r.instantiate::<CompetitorData>("error: CompetitorData instantiation failed");
    r.status_model::<CompetitorsResponse>("error: CompetitorsResponse status field not set correctly");
    r.instantiate::<CorporateActionData>("error: CorporateActionData instantiation failed");
    r.instantiate::<CorporateActionEventDetail>("error: CorporateActionEventDetail instantiation failed");
    r.status_model::<CorporateActionsResponse>("error: CorporateActionsResponse status field not set correctly");
    r.instantiate::<FinancialStatementEntry>("error: FinancialStatementEntry instantiation failed");
    r.instantiate::<HistoryItem>("error: HistoryItem instantiation failed");
    r.instantiate::<IncomeStatementData>("error: IncomeStatementData instantiation failed");
    r.instantiate::<IncomeStatementEntry>("error: IncomeStatementEntry instantiation failed");
    r.status_model::<IncomeStatementResponse>("error: IncomeStatementResponse status field not set correctly");
    r.instantiate::<KeyRatioData>("error: KeyRatioData instantiation failed");
    r.status_model::<KeyRatiosResponse>("error: KeyRatiosResponse status field not set correctly");
    r.instantiate::<SectorMarketCapAmount>("error: SectorMarketCapAmount instantiation failed");
    r.instantiate::<ShareHoldingData>("error: ShareHoldingData instantiation failed");
    r.status_model::<ShareHoldingsResponse>("error: ShareHoldingsResponse status field not set correctly");
}

/// IpoApi block; apply/cancel blocks funds via UPI and stays off unless RUN_DESTRUCTIVE_IPO_TESTS.
async fn ipo(r: &mut Runner, c: &Configuration) {
    r.ok(&ipo_api::get_ipo_listing(c, Some("open"), Some("regular"), Some("1"), Some("20")).await,
         "Exception when calling IpoApi->get_ipo_listing", "error in get_ipo_listing API");
    r.expect(&ipo_api::get_ipo_details(c, "sample-ipo-slug").await,
             "get_ipo_details giving wrong error response", &["UDAPI100500"]);
    r.ok(&ipo_api::get_ipo_orders(c, None, None).await,
         "Exception when calling IpoApi->get_ipo_orders", "error in get_ipo_orders API");
    r.expect(&ipo_api::get_ipo_order_by_id(c, "sample-ipo-order-id").await,
             "get_ipo_order_by_id giving wrong error response", &["UDAPI1238"]);

    if !RUN_DESTRUCTIVE_IPO_TESTS {
        return;
    }
    let exc = "Exception when calling IpoApi ipo order write ops";
    let body = models::IpoApplyRequest::new("sample-ipo-slug".into(), "someone@upi".into(),
                                            models::ipo_apply_request::Category::Ind,
                                            vec![models::IpoBidRequest::new(10, 150.0)]);
    let applied = ipo_api::apply_for_ipo(c, body).await;
    let order_id = applied.as_ref().ok().and_then(|a| a.data.as_ref()?.order_id.clone());
    r.check(&applied, |_| order_id.is_some(), exc, "apply_for_ipo returned no order id");
    let Some(order_id) = order_id else { return };

    let cancelled = ipo_api::cancel_ipo_order(c, &order_id).await;
    r.ok(&cancelled, exc, "error in cancel_ipo_order");
    if let Ok(x) = &cancelled {
        println!("ipo apply/cancel cycle: {}", status_of(x));
    }
}

/// Smartlist block (Python's MarketApi).
async fn smartlist(r: &mut Runner, c: &Configuration) {
    r.ok(&market_api::get_smartlist_options(c, Some("INDEX"), Some("TOP_TRADED"), Some(1), Some(50)).await,
         "Exception when calling MarketApi->get_smartlist_options", "error in get_smartlist_options API");
    r.ok(&market_api::get_smartlist_futures(c, Some("STOCK"), Some("MOST_ACTIVE"), Some(1), Some(50)).await,
         "Exception when calling MarketApi->get_smartlist_futures", "error in get_smartlist_futures API");
    r.ok(&market_api::get_smartlist_mtf(c, Some(1), Some(50)).await,
         "Exception when calling MarketApi->get_smartlist_mtf", "error in get_smartlist_mtf API");
}

/// Payout block; initiate/modify/cancel move real funds and stay off unless RUN_DESTRUCTIVE_PAYOUT_TESTS.
async fn payout(r: &mut Runner, c: &Configuration) {
    r.ok(&user_api::get_payout_history(c).await,
         "Exception when calling UserApi->get_payout_history", "error in get_payout_history API");
    r.ok(&user_api::get_payout_modes(c).await,
         "Exception when calling UserApi->get_payout_modes", "error in get_payout_modes API");

    if !RUN_DESTRUCTIVE_PAYOUT_TESTS {
        return;
    }
    let exc = "Exception when calling UserApi payout write ops";
    let initiated = user_api::initiate_payout(c, models::InitiatePayoutRequest::new("IMPS".into(), 1.0)).await;
    let id = initiated.as_ref().ok().and_then(|p| p.data.as_ref()?.transaction_id.clone());
    r.check(&initiated, |_| id.is_some(), exc, "initiate_payout returned no transaction id");
    let Some(id) = id else { return };

    r.ok(&user_api::modify_payout(c, &id, models::ModifyPayoutRequest::new(2.0)).await, exc, "error in modify_payout");

    let cancelled = user_api::cancel_payout(c, &id).await;
    r.ok(&cancelled, exc, "error in cancel_payout");
    if let Ok(x) = &cancelled {
        println!("payout initiate/modify/cancel cycle: {}", status_of(x));
    }
}

/// US Stocks block; estimate and margin place nothing.
async fn us_stocks(r: &mut Runner, c: &Configuration) {
    r.ok(&us_market_api::get_us_market_status(c).await,
         "Exception when calling UsMarketHolidaysAndTimingsApi->get_us_market_status", "error in get_us_market_status API");
    r.ok(&us_market_api::get_us_holidays(c).await,
         "Exception when calling UsMarketHolidaysAndTimingsApi->get_us_holidays", "error in get_us_holidays API");
    r.ok(&us_market_api::get_us_holiday(c, "2026-11-26").await,
         "Exception when calling UsMarketHolidaysAndTimingsApi->get_us_holiday", "error in get_us_holiday API");
    r.ok(&us_market_api::get_us_exchange_timings(c, "2026-11-27").await,
         "Exception when calling UsMarketHolidaysAndTimingsApi->get_us_exchange_timings",
         "error in get_us_exchange_timings API");
    r.ok(&us_stocks_funds_api::get_us_funds(c).await,
         "Exception when calling UsStocksFundsApi->get_us_funds", "error in get_us_funds API");
    r.ok(&us_stocks_portfolio_api::get_us_holdings(c).await,
         "Exception when calling UsStocksPortfolioApi->get_us_holdings", "error in get_us_holdings API");
    r.ok(&us_stocks_order_api::get_us_order_book(c, None).await,
         "Exception when calling UsStocksOrderApi->get_us_order_book", "error in get_us_order_book API");
    r.expect(&us_stocks_order_api::get_us_order_details(c, "sample-us-order-id").await,
             "get_us_order_details giving wrong error response", &["UDAPI100010"]);
    r.ok(&us_stocks_order_api::estimate_us_order(c, us_estimate_body()).await,
         "Exception when calling UsStocksOrderApi->estimate_us_order", "error in estimate_us_order API");
    let margin = models::UsMarginRequest::new(vec![us_estimate_body()]);
    r.ok(&us_stocks_charges_api::calculate_us_margin(c, margin).await,
         "Exception when calling UsStocksChargesApi->calculate_us_margin", "error in calculate_us_margin API");
}

/// IPO, payout and US stocks model checks.
fn new_models(r: &mut Runner) {
    use models::*;

    let listing = IpoListingData {
        symbol: Some("XYZ".into()),
        status: Some(ipo_listing_data::Status::Open),
        ..Default::default()
    };
    r.model(listing.symbol.as_deref() == Some("XYZ"), "error: IpoListingData fields not set correctly");

    let meta = IpoMetaData { page: Some(Pagination { page_number: Some(1), ..Default::default() }) };
    r.model(meta.page.as_ref().and_then(|p| p.page_number) == Some(1), "error: IpoMetaData fields not set correctly");

    let listing_resp = IpoListingResponse {
        status: Some(ipo_listing_response::Status::Success),
        data: Some(vec![listing]),
        meta_data: Some(meta.clone()),
    };
    r.model(status_of(&listing_resp) == "success", "error: IpoListingResponse status field not set correctly");

    let timeline = IpoTimeline { listing_date: Some("2026-07-01".into()), ..Default::default() };
    r.model(timeline.listing_date.as_deref() == Some("2026-07-01"), "error: IpoTimeline fields not set correctly");

    let registrar = IpoRegistrarInfo { name: Some("Registrar Co".into()), ..Default::default() };
    r.model(registrar.name.as_deref() == Some("Registrar Co"), "error: IpoRegistrarInfo fields not set correctly");

    let details = IpoDetailsData {
        id: Some("abc".into()),
        symbol: Some("XYZ".into()),
        lot_size: Some(10),
        timeline: Some(timeline),
        registrar_info: Some(registrar),
        ..Default::default()
    };
    r.model(details.lot_size == Some(10), "error: IpoDetailsData fields not set correctly");

    let details_resp = IpoDetailsResponse { status: Some(ipo_details_response::Status::Success), data: Some(details) };
    r.model(status_of(&details_resp) == "success", "error: IpoDetailsResponse status field not set correctly");

    let investor = IpoInvestorType {
        category: Some(ipo_investor_type::Category::Ind),
        description: Some("Individual Investor".into()),
    };
    r.model(investor.category == Some(ipo_investor_type::Category::Ind), "error: IpoInvestorType fields not set correctly");

    let with_investors = IpoDetailsData {
        id: Some("abc".into()),
        investors: Some(vec![investor.clone()]),
        ..Default::default()
    };
    r.model(with_investors.investors.as_ref().and_then(|v| v.first()?.category) == Some(ipo_investor_type::Category::Ind),
            "error: IpoDetailsData investors field not set correctly");

    let listing_investors = IpoListingData {
        symbol: Some("XYZ".into()),
        investors: Some(vec![investor]),
        ..Default::default()
    };
    r.model(listing_investors.investors.as_ref().and_then(|v| v.first()?.description.as_deref())
                == Some("Individual Investor"),
            "error: IpoListingData investors field not set correctly");

    let bid = IpoBidRequest::new(10, 150.5);
    r.model(bid.quantity == 10 && bid.price == 150.5, "error: IpoBidRequest fields not set correctly");

    let apply = IpoApplyRequest::new("sample-ipo-slug".into(), "someone@upi".into(), ipo_apply_request::Category::Ind,
                                     vec![bid]);
    r.model(apply.upi == "someone@upi" && apply.bids.len() == 1, "error: IpoApplyRequest fields not set correctly");

    let apply_data = IpoApplyData { order_id: Some("O1".into()) };
    r.model(apply_data.order_id.as_deref() == Some("O1"), "error: IpoApplyData fields not set correctly");

    let apply_resp = IpoApplyResponse { status: Some(ipo_apply_response::Status::Success), data: Some(apply_data) };
    r.model(status_of(&apply_resp) == "success", "error: IpoApplyResponse status field not set correctly");

    let order_bid = IpoOrderBid {
        quantity: Some(10),
        price: Some(150.5),
        amount: Some(1505.0),
        message: Some("accepted".into()),
    };
    r.model(order_bid.amount == Some(1505.0), "error: IpoOrderBid fields not set correctly");

    let order_data = IpoOrderData {
        id: Some("abc".into()),
        symbol: Some("XYZ".into()),
        exchange: Some("NSE".into()),
        order_id: Some("O1".into()),
        order_status: Some("COMPLETE".into()),
        category: Some("IND".into()),
        issue_type: Some(ipo_order_data::IssueType::Regular),
        units_allotted: Some(10),
        bids: Some(vec![order_bid]),
        ..Default::default()
    };
    r.model(order_data.order_id.as_deref() == Some("O1") && order_data.units_allotted == Some(10),
            "error: IpoOrderData fields not set correctly");

    let order_resp = IpoOrderResponse {
        status: Some(ipo_order_response::Status::Success),
        data: Some(vec![order_data.clone()]),
        meta_data: Some(meta),
    };
    r.model(status_of(&order_resp) == "success", "error: IpoOrderResponse status field not set correctly");

    let order_detail = IpoOrderDetailResponse {
        status: Some(ipo_order_detail_response::Status::Success),
        data: Some(order_data),
    };
    r.model(order_detail.data.as_ref().and_then(|d| d.symbol.as_deref()) == Some("XYZ"),
            "error: IpoOrderDetailResponse fields not set correctly");

    let cancel_data = IpoCancelData { order_id: Some("O1".into()), status: Some("CANCELLED".into()) };
    r.model(cancel_data.status.as_deref() == Some("CANCELLED"), "error: IpoCancelData fields not set correctly");

    let cancel_resp = IpoCancelResponse { status: Some(ipo_cancel_response::Status::Success), data: Some(cancel_data) };
    r.model(cancel_resp.data.as_ref().and_then(|d| d.order_id.as_deref()) == Some("O1"),
            "error: IpoCancelResponse fields not set correctly");

    let initiate = InitiatePayoutRequest::new("IMPS".into(), 500.0);
    r.model(initiate.amount == 500.0, "error: InitiatePayoutRequest fields not set correctly");

    let modify = ModifyPayoutRequest::new(750.0);
    r.model(modify.amount == 750.0, "error: ModifyPayoutRequest fields not set correctly");

    let payout = PayoutDetails {
        status: Some("SUCCESS".into()),
        transaction_id: Some("T1".into()),
        amount: Some(500.0),
        ..Default::default()
    };
    r.model(payout.transaction_id.as_deref() == Some("T1"), "error: PayoutDetails fields not set correctly");

    let payout_resp = PayoutDetailsResponse { status: Some(payout_details_response::Status::Success), data: Some(payout) };
    r.model(status_of(&payout_resp) == "success", "error: PayoutDetailsResponse status field not set correctly");

    // Rust has no PayoutModesData model (data is free-form JSON), so Python's instantiation check has no counterpart
    let modes_resp = PayoutModesResponse {
        status: Some(payout_modes_response::Status::Success),
        data: Some(Value::Object(Default::default())),
    };
    r.model(status_of(&modes_resp) == "success", "error: PayoutModesResponse status field not set correctly");

    use us_place_order_request::{OrderType, TransactionType, Validity};
    let us_place = UsPlaceOrderRequest {
        amount: Some(25.0),
        ..UsPlaceOrderRequest::new(Validity::Day, "K".into(), TransactionType::Buy, OrderType::Market)
    };
    r.model(us_place.amount == Some(25.0), "error: UsPlaceOrderRequest fields not set correctly");

    let us_margin = UsMarginRequest::new(vec![UsOrderEstimateRequest::new(
        1.25, "K".into(), us_order_estimate_request::TransactionType::Buy, us_order_estimate_request::OrderType::Market,
    )]);
    r.model(us_margin.instruments[0].quantity == 1.25, "error: UsMarginRequest fields not set correctly");

    let us_order = UsOrderResponse {
        status: Some(us_order_response::Status::Success),
        data: Some(UsOrderData { order_id: Some("O1".into()) }),
    };
    r.model(us_order.data.as_ref().and_then(|d| d.order_id.as_deref()) == Some("O1"),
            "error: UsOrderResponse fields not set correctly");

    let us_estimate = UsOrderEstimateResponse {
        status: Some(us_order_estimate_response::Status::Success),
        data: Some(UsOrderEstimateData { total_charges: Some(1.5), estimated_total: Some(101.5), ..Default::default() }),
    };
    r.model(us_estimate.data.as_ref().and_then(|d| d.estimated_total) == Some(101.5),
            "error: UsOrderEstimateResponse fields not set correctly");

    let book_data = UsOrderBookData {
        order_id: Some("O1".into()),
        status: Some(us_order_book_data::Status::Open),
        quantity: Some(1.5),
        fractionable: Some(true),
        ..Default::default()
    };
    let book = UsOrderBookResponse {
        status: Some(us_order_book_response::Status::Success),
        data: Some(vec![book_data.clone()]),
    };
    let book_details = UsOrderDetailsResponse {
        status: Some(us_order_details_response::Status::Success),
        data: Some(book_data),
    };
    r.model(book.data.as_ref().and_then(|v| v.first()?.status) == Some(us_order_book_data::Status::Open)
                && book_details.data.as_ref().and_then(|d| d.quantity) == Some(1.5),
            "error: UsOrderBookResponse/UsOrderDetailsResponse fields not set correctly");

    let us_margin_resp = UsMarginResponse {
        status: Some(us_margin_response::Status::Success),
        data: Some(UsMarginData {
            margins: Some(vec![UsOrderMargin {
                instrument_key: Some("K".into()),
                required_margin: Some(101.2),
                ..Default::default()
            }]),
            sufficient: Some(true),
            ..Default::default()
        }),
    };
    r.model(us_margin_resp.data.as_ref().and_then(|d| d.margins.as_ref()?.first()?.required_margin) == Some(101.2),
            "error: UsMarginResponse fields not set correctly");

    let us_funds = UsFundsResponse {
        status: Some(us_funds_response::Status::Success),
        data: Some(UsFundsData { cash: Some(100.0), exchange_rate: Some(88.5), ..Default::default() }),
    };
    r.model(us_funds.data.as_ref().and_then(|d| d.exchange_rate) == Some(88.5),
            "error: UsFundsResponse fields not set correctly");

    let us_holdings = UsHoldingsResponse {
        status: Some(us_holdings_response::Status::Success),
        data: Some(vec![UsHoldingData { instrument_key: Some("K".into()), quantity: Some(2.5), ..Default::default() }]),
    };
    r.model(us_holdings.data.as_ref().and_then(|v| v.first()?.quantity) == Some(2.5),
            "error: UsHoldingsResponse fields not set correctly");

    let us_holiday = GetUsHolidayResponse {
        status: Some(get_us_holiday_response::Status::Success),
        data: Some(vec![UsHolidayData {
            date: Some("2026-11-26".into()),
            holiday_type: Some(us_holiday_data::HolidayType::TradingHoliday),
        }]),
    };
    r.model(us_holiday.data.as_ref().and_then(|v| v.first()?.date.as_deref()) == Some("2026-11-26"),
            "error: GetUsHolidayResponse fields not set correctly");

    let us_timing = GetUsExchangeTimingResponse {
        status: Some(get_us_exchange_timing_response::Status::Success),
        data: Some(vec![UsExchangeTimingData {
            exchange: Some("US".into()),
            start_time: Some(1),
            end_time: Some(2),
            ..Default::default()
        }]),
    };
    r.model(us_timing.data.as_ref().and_then(|v| v.first()?.end_time) == Some(2),
            "error: GetUsExchangeTimingResponse fields not set correctly");
}

/// Final logout; it invalidates the token.
async fn logout(r: &mut Runner, c: &Configuration) {
    let res = login_api::logout(c).await;
    r.ok(&res, "Exception when calling LoginApi->logout", "error in logout");
    if let Ok(out) = &res {
        println!("{}", checks::to_json(out));
        println!("successfully logged out");
    }
}
