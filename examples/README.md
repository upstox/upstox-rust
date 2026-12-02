# Upstox Developer API – Example Code

This folder contains **ready-to-use Rust samples** for the [Upstox API](https://upstox.com/developer/api-documentation/open-api). Each example shows how to call the API using the official Upstox Rust SDK.

## Why use these samples?

- **Quick start** — Copy-paste examples for common flows (login, orders, market data, portfolio).
- **Correct usage** — Request/response patterns, error handling, and API version usage as recommended by Upstox.
- **Reference** — See how to build `PlaceOrderRequest`, historical data params, and other API payloads.

Use these samples to build trading apps, dashboards, or integrations without guessing request shapes or SDK usage.

## Prerequisites

- **Rust** 1.80+ with Cargo
- **SDK**: `cargo add upstox-rust serde_json` and `cargo add tokio --features full` (see the [root README](../README.md)); the samples print responses with `serde_json`
- **Upstox developer account** and API credentials (client ID, client secret, redirect URI).
- **Access token** for authenticated APIs (obtain via [Login API](login/) samples).

For full setup, sandbox mode, and auth flow, see the main [Upstox Rust SDK README](../README.md) in the repo root.

## Folder structure

Samples are grouped by API area. Each `.md` file contains one or more complete Rust programs (`#[tokio::main] async fn main` included) you can run after replacing placeholders like `{your_access_token}` and `{your_client_id}`.

Every program follows the same pattern: create a configuration with `upstox::client(token)`, call `<tag>_api::<operation>(&configuration, ...).await`, and print the returned model, or the error (`Error::ResponseError` holds the HTTP status and the API's error body).

| Folder | Description |
|--------|-------------|
| [**login/**](login/) | Authentication: get token from auth code, access-token request, logout. |
| [**user/**](user/) | User profile, fund and margin details, IP management, kill switch. |
| [**orders/**](orders/) | Order lifecycle: place (single/multi, v2 & v3), modify, cancel, order book, order details, order history, trades, historical trades, exit all positions. |
| [**portfolio/**](portfolio/) | Positions, holdings, MTF positions, convert positions. |
| [**market-quote/**](market-quote/) | LTP, full market quotes (v2 & v3), OHLC (v2 & v3), option Greeks. |
| [**historical-data/**](historical-data/) | Historical and intraday candle data (v2 & v3). |
| [**option-chain/**](option-chain/) | Option contracts, put-call option chain. |
| [**expired-instruments/**](expired-instruments/) | Expiries, expired future/option contracts, expired historical candle data. |
| [**market-information/**](market-information/) | Exchange status, market timings, market holidays, OI, change in OI, PCR, max pain, FII, and DII. |
| [**smartlist/**](smartlist/) | Analytics-enriched smartlists for options, futures, and MTF stocks. |
| [**ipo/**](ipo/) | IPO listing (by status/issue type), IPO details by id, and IPO orders — apply, list, fetch by order id and cancel. |
| [**us-stocks/**](us-stocks/) | US stocks: place/cancel orders, order book and details, charge estimate and margin, funds, holdings, and US market status, holidays and timings. |
| [**gtt-orders/**](gtt-orders/) | Place, modify, cancel, and get details for GTT (Good Till Triggered) orders. |
| [**margins/**](margins/) | Margin details. |
| [**charges/**](charges/) | Brokerage details. |
| [**mutual-funds-api/**](mutual-funds-api/) | Mutual fund holdings, orders, order details, and SIPs. |
| [**payments-api/**](payments-api/) | Payin and payout history. |
| [**payout/**](payout/) | Payout history, payout modes, and initiate/modify/cancel payout. |
| [**news/**](news/) | News articles by instrument keys, positions, or holdings. |
| [**fundamentals/**](fundamentals/) | Company profile, balance sheet, cash flow, income statement, key ratios, share holdings, corporate actions, and competitors. |
| [**trade-profit-and-loss/**](trade-profit-and-loss/) | P&amp;L report, report metadata, trade charges. |
| [**strategies/**](strategies/) | Ready-to-run options strategy examples for Nifty 50 (bullish, bearish, neutral, others). |
| [**websocket/**](websocket/) | Live market data (`MarketDataStreamerV3`) and order/portfolio updates (`PortfolioDataStreamer`) over WebSocket. |

### Options Strategies

Each strategy program searches for the required Nifty 50 option legs using the Instruments API (`instruments_api::search_instrument`) and places market orders via the v3 Order API (`order_v3_api::place_order`). Run one with `cargo run -p upstox-examples --bin <name>` (e.g. `--bin bull_call_spread`); they read the token from `UPSTOX_ACCESS_TOKEN` and place real orders.

#### [Bullish](strategies/bullish/)

| File | Strategy | Legs |
|------|----------|------|
| [buy_call.rs](strategies/bullish/code/buy_call.rs) | [**Buy Call**](strategies/bullish/README.md#buy-call--codebuy_callrs) | BUY ATM CE |
| [sell_put.rs](strategies/bullish/code/sell_put.rs) | [**Sell Put**](strategies/bullish/README.md#sell-put--codesell_putrs) | SELL ATM PE |
| [bull_call_spread.rs](strategies/bullish/code/bull_call_spread.rs) | [**Bull Call Spread**](strategies/bullish/README.md#bull-call-spread--codebull_call_spreadrs) | BUY ATM CE + SELL ATM+1 CE |
| [bull_put_spread.rs](strategies/bullish/code/bull_put_spread.rs) | [**Bull Put Spread**](strategies/bullish/README.md#bull-put-spread--codebull_put_spreadrs) | SELL ATM PE + BUY ATM-1 PE |
| [bull_butterfly.rs](strategies/bullish/code/bull_butterfly.rs) | [**Bull Butterfly**](strategies/bullish/README.md#bull-butterfly--codebull_butterflyrs) | BUY ATM CE + SELL 2× ATM+1 CE + BUY ATM+2 CE |
| [bull_condor.rs](strategies/bullish/code/bull_condor.rs) | [**Bull Condor**](strategies/bullish/README.md#bull-condor--codebull_condorrs) | BUY ATM CE + SELL ATM+1 CE + SELL ATM+2 CE + BUY ATM+3 CE |
| [long_calendar_call.rs](strategies/bullish/code/long_calendar_call.rs) | [**Long Calendar with Calls**](strategies/bullish/README.md#long-calendar-with-calls--codelong_calendar_callrs) | SELL current-week ATM CE + BUY next-week ATM CE |
| [long_synthetic_future.rs](strategies/bullish/code/long_synthetic_future.rs) | [**Long Synthetic Future**](strategies/bullish/README.md#long-synthetic-future--codelong_synthetic_futurers) | BUY ATM CE + SELL ATM PE |
| [call_ratio_back_spread.rs](strategies/bullish/code/call_ratio_back_spread.rs) | [**Call Ratio Back Spread**](strategies/bullish/README.md#call-ratio-back-spread--codecall_ratio_back_spreadrs) | SELL 1× ATM CE + BUY 2× ATM+1 CE |
| [range_forward.rs](strategies/bullish/code/range_forward.rs) | [**Range Forward**](strategies/bullish/README.md#range-forward--coderange_forwardrs) | SELL ATM-1 PE + BUY ATM+1 CE |

#### [Bearish](strategies/bearish/)

| File | Strategy | Legs |
|------|----------|------|
| [buy_put.rs](strategies/bearish/code/buy_put.rs) | [**Buy Put**](strategies/bearish/README.md#buy-put--codebuy_putrs) | BUY ATM PE |
| [sell_call.rs](strategies/bearish/code/sell_call.rs) | [**Sell Call**](strategies/bearish/README.md#sell-call--codesell_callrs) | SELL ATM CE |
| [bear_call_spread.rs](strategies/bearish/code/bear_call_spread.rs) | [**Bear Call Spread**](strategies/bearish/README.md#bear-call-spread--codebear_call_spreadrs) | SELL ATM CE + BUY ATM+1 CE |
| [bear_put_spread.rs](strategies/bearish/code/bear_put_spread.rs) | [**Bear Put Spread**](strategies/bearish/README.md#bear-put-spread--codebear_put_spreadrs) | BUY ATM PE + SELL ATM-1 PE |
| [bear_butterfly.rs](strategies/bearish/code/bear_butterfly.rs) | [**Bear Butterfly**](strategies/bearish/README.md#bear-butterfly--codebear_butterflyrs) | BUY ATM PE + SELL 2× ATM-1 PE + BUY ATM-2 PE |
| [bear_condor.rs](strategies/bearish/code/bear_condor.rs) | [**Bear Condor**](strategies/bearish/README.md#bear-condor--codebear_condorrs) | BUY ATM PE + SELL ATM-1 PE + SELL ATM-2 PE + BUY ATM-3 PE |
| [long_calendar_put.rs](strategies/bearish/code/long_calendar_put.rs) | [**Long Calendar with Puts**](strategies/bearish/README.md#long-calendar-with-puts--codelong_calendar_putrs) | SELL current-week ATM PE + BUY next-week ATM PE |
| [short_synthetic_future.rs](strategies/bearish/code/short_synthetic_future.rs) | [**Short Synthetic Future**](strategies/bearish/README.md#short-synthetic-future--codeshort_synthetic_futurers) | SELL ATM CE + BUY ATM PE |
| [put_ratio_back_spread.rs](strategies/bearish/code/put_ratio_back_spread.rs) | [**Put Ratio Back Spread**](strategies/bearish/README.md#put-ratio-back-spread--codeput_ratio_back_spreadrs) | SELL 1× ATM PE + BUY 2× ATM-1 PE |
| [risk_reversal.rs](strategies/bearish/code/risk_reversal.rs) | [**Risk Reversal**](strategies/bearish/README.md#risk-reversal--coderisk_reversalrs) | SELL ATM+1 CE + BUY ATM-1 PE |

#### [Neutral](strategies/neutral/)

| File | Strategy | Legs |
|------|----------|------|
| [short_straddle.rs](strategies/neutral/code/short_straddle.rs) | [**Short Straddle**](strategies/neutral/README.md#short-straddle--codeshort_straddlers) | SELL ATM CE + SELL ATM PE |
| [short_strangle.rs](strategies/neutral/code/short_strangle.rs) | [**Short Strangle**](strategies/neutral/README.md#short-strangle--codeshort_stranglers) | SELL ATM+1 CE + SELL ATM-1 PE |
| [iron_butterfly.rs](strategies/neutral/code/iron_butterfly.rs) | [**Iron Butterfly**](strategies/neutral/README.md#iron-butterfly--codeiron_butterflyrs) | SELL ATM CE + SELL ATM PE + BUY ATM+2 CE + BUY ATM-2 PE |
| [batman.rs](strategies/neutral/code/batman.rs) | [**Batman**](strategies/neutral/README.md#batman--codebatmanrs) | BUY ATM CE + SELL 2× ATM+1 CE + BUY ATM+2 CE + BUY ATM PE + SELL 2× ATM-1 PE + BUY ATM-2 PE |
| [short_iron_condor.rs](strategies/neutral/code/short_iron_condor.rs) | [**Short Iron Condor**](strategies/neutral/README.md#short-iron-condor--codeshort_iron_condorrs) | SELL ATM+1 CE + BUY ATM+2 CE + SELL ATM-1 PE + BUY ATM-2 PE |

#### [Others](strategies/others/)

| File | Strategy | Legs |
|------|----------|------|
| [long_straddle.rs](strategies/others/code/long_straddle.rs) | [**Long Straddle**](strategies/others/README.md#long-straddle--codelong_straddlers) | BUY ATM CE + BUY ATM PE |
| [long_strangle.rs](strategies/others/code/long_strangle.rs) | [**Long Strangle**](strategies/others/README.md#long-strangle--codelong_stranglers) | BUY ATM+1 CE + BUY ATM-1 PE |
| [call_ratio_spread.rs](strategies/others/code/call_ratio_spread.rs) | [**Call Ratio Spread**](strategies/others/README.md#call-ratio-spread--codecall_ratio_spreadrs) | BUY 1× ATM CE + SELL 2× ATM+1 CE |
| [put_ratio_spread.rs](strategies/others/code/put_ratio_spread.rs) | [**Put Ratio Spread**](strategies/others/README.md#put-ratio-spread--codeput_ratio_spreadrs) | BUY 1× ATM PE + SELL 2× ATM-1 PE |
| [long_iron_butterfly.rs](strategies/others/code/long_iron_butterfly.rs) | [**Long Iron Butterfly**](strategies/others/README.md#long-iron-butterfly--codelong_iron_butterflyrs) | BUY ATM CE + BUY ATM PE + SELL ATM+2 CE + SELL ATM-2 PE |
| [long_iron_condor.rs](strategies/others/code/long_iron_condor.rs) | [**Long Iron Condor**](strategies/others/README.md#long-iron-condor--codelong_iron_condorrs) | BUY ATM+1 CE + SELL ATM+2 CE + BUY ATM-1 PE + SELL ATM-2 PE |
| [strip.rs](strategies/others/code/strip.rs) | [**Strip**](strategies/others/README.md#strip--codestriprs) | BUY 1× ATM CE + BUY 2× ATM PE |
| [strap.rs](strategies/others/code/strap.rs) | [**Strap**](strategies/others/README.md#strap--codestraprs) | BUY 2× ATM CE + BUY 1× ATM PE |

## Documentation

- [Upstox API Documentation](https://upstox.com/developer/api-documentation)
- [Upstox Rust SDK API reference](../docs/API_REFERENCE.md)
