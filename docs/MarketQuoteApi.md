# upstox_client::apis::market_quote_api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_full_market_quote**](MarketQuoteApi.md#get_full_market_quote) | **GET** /v2/market-quote/quotes | Market quotes and instruments - Full market quotes
[**get_market_quote_ohlc**](MarketQuoteApi.md#get_market_quote_ohlc) | **GET** /v2/market-quote/ohlc | Market quotes and instruments - OHLC quotes
[**ltp**](MarketQuoteApi.md#ltp) | **GET** /v2/market-quote/ltp | Market quotes and instruments - LTP quotes.



## get_full_market_quote

> models::GetFullMarketQuoteResponse get_full_market_quote(symbol, instrument_key)

Market quotes and instruments - Full market quotes

This API provides the functionality to retrieve the full market quotes for one or more instruments.This API returns the complete market data snapshot of up to 500 instruments in one go.

### Example

```rust
use upstox_client::apis::market_quote_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let symbol = Some("symbol_example"); // Option<&str> (optional)
    let instrument_key = Some("instrument_key_example"); // Option<&str> (optional)

    // Market quotes and instruments - Full market quotes
    match market_quote_api::get_full_market_quote(&configuration, symbol, instrument_key).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_quote_api::get_full_market_quote: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**symbol** | Option<**String**> | Comma separated list of symbols |  |
**instrument_key** | Option<**String**> | Comma separated list of instrument keys |  |

### Return type

[**models::GetFullMarketQuoteResponse**](GetFullMarketQuoteResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_market_quote_ohlc

> models::GetMarketQuoteOhlcResponse get_market_quote_ohlc(interval, symbol, instrument_key)

Market quotes and instruments - OHLC quotes

This API provides the functionality to retrieve the OHLC quotes for one or more instruments.This API returns the OHLC snapshots of up to 1000 instruments in one go.

### Example

```rust
use upstox_client::apis::market_quote_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let interval = "interval_example"; // &str
    let symbol = Some("symbol_example"); // Option<&str> (optional)
    let instrument_key = Some("instrument_key_example"); // Option<&str> (optional)

    // Market quotes and instruments - OHLC quotes
    match market_quote_api::get_market_quote_ohlc(&configuration, interval, symbol, instrument_key).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_quote_api::get_market_quote_ohlc: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**interval** | **String** | Interval to get ohlc data | [required] |
**symbol** | Option<**String**> | Comma separated list of symbols |  |
**instrument_key** | Option<**String**> | Comma separated list of instrument keys |  |

### Return type

[**models::GetMarketQuoteOhlcResponse**](GetMarketQuoteOHLCResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## ltp

> models::GetMarketQuoteLastTradedPriceResponse ltp(symbol, instrument_key)

Market quotes and instruments - LTP quotes.

This API provides the functionality to retrieve the LTP quotes for one or more instruments.This API returns the LTPs of up to 1000 instruments in one go.

### Example

```rust
use upstox_client::apis::market_quote_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let symbol = Some("symbol_example"); // Option<&str> (optional)
    let instrument_key = Some("instrument_key_example"); // Option<&str> (optional)

    // Market quotes and instruments - LTP quotes.
    match market_quote_api::ltp(&configuration, symbol, instrument_key).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_quote_api::ltp: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**symbol** | Option<**String**> | Comma separated list of symbols |  |
**instrument_key** | Option<**String**> | Comma separated list of instrument keys |  |

### Return type

[**models::GetMarketQuoteLastTradedPriceResponse**](GetMarketQuoteLastTradedPriceResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

