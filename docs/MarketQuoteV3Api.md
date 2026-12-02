# upstox_client::apis::market_quote_v3_api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_full_market_quote_v3**](MarketQuoteV3Api.md#get_full_market_quote_v3) | **GET** /v3/market-quote/quotes | Market quotes and instruments - Full market quotes
[**get_ltp**](MarketQuoteV3Api.md#get_ltp) | **GET** /v3/market-quote/ltp | Market quotes and instruments - LTP quotes.
[**get_market_quote_ohlc**](MarketQuoteV3Api.md#get_market_quote_ohlc) | **GET** /v3/market-quote/ohlc | Market quotes and instruments - OHLC quotes
[**get_market_quote_option_greek**](MarketQuoteV3Api.md#get_market_quote_option_greek) | **GET** /v3/market-quote/option-greek | Market quotes and instruments - Option Greek



## get_full_market_quote_v3

> models::GetFullMarketQuoteResponseV3 get_full_market_quote_v3(instrument_key)

Market quotes and instruments - Full market quotes

This API provides the functionality to retrieve the full market quotes for one or more instruments.This API returns the complete market data snapshot of up to 500 instruments in one go, widened to carry every field published on the upstream extended feed.

### Example

```rust
use upstox_client::apis::market_quote_v3_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let instrument_key = Some("instrument_key_example"); // Option<&str> (optional)

    // Market quotes and instruments - Full market quotes
    match market_quote_v3_api::get_full_market_quote_v3(&configuration, instrument_key).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_quote_v3_api::get_full_market_quote_v3: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_key** | Option<**String**> | Comma separated list of instrument keys |  |

### Return type

[**models::GetFullMarketQuoteResponseV3**](GetFullMarketQuoteResponseV3.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_ltp

> models::GetMarketQuoteLastTradedPriceResponseV3 get_ltp(instrument_key)

Market quotes and instruments - LTP quotes.

This API provides the functionality to retrieve the LTP quotes for one or more instruments.This API returns the LTPs of up to 500 instruments in one go.

### Example

```rust
use upstox_client::apis::market_quote_v3_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let instrument_key = Some("instrument_key_example"); // Option<&str> (optional)

    // Market quotes and instruments - LTP quotes.
    match market_quote_v3_api::get_ltp(&configuration, instrument_key).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_quote_v3_api::get_ltp: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_key** | Option<**String**> | Comma separated list of instrument keys |  |

### Return type

[**models::GetMarketQuoteLastTradedPriceResponseV3**](GetMarketQuoteLastTradedPriceResponseV3.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_market_quote_ohlc

> models::GetMarketQuoteOhlcResponseV3 get_market_quote_ohlc(interval, instrument_key)

Market quotes and instruments - OHLC quotes

This API provides the functionality to retrieve the OHLC quotes for one or more instruments.This API returns the OHLC snapshots of up to 500 instruments in one go.

### Example

```rust
use upstox_client::apis::market_quote_v3_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let interval = "interval_example"; // &str
    let instrument_key = Some("instrument_key_example"); // Option<&str> (optional)

    // Market quotes and instruments - OHLC quotes
    match market_quote_v3_api::get_market_quote_ohlc(&configuration, interval, instrument_key).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_quote_v3_api::get_market_quote_ohlc: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**interval** | **String** | Interval to get ohlc data | [required] |
**instrument_key** | Option<**String**> | Comma separated list of instrument keys |  |

### Return type

[**models::GetMarketQuoteOhlcResponseV3**](GetMarketQuoteOHLCResponseV3.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_market_quote_option_greek

> models::GetMarketQuoteOptionGreekResponseV3 get_market_quote_option_greek(instrument_key)

Market quotes and instruments - Option Greek

This API provides the functionality to retrieve the Option Greek data for one or more instruments.This API returns the Option Greek data of up to 500 instruments in one go.

### Example

```rust
use upstox_client::apis::market_quote_v3_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let instrument_key = Some("instrument_key_example"); // Option<&str> (optional)

    // Market quotes and instruments - Option Greek
    match market_quote_v3_api::get_market_quote_option_greek(&configuration, instrument_key).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_quote_v3_api::get_market_quote_option_greek: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_key** | Option<**String**> | Comma separated list of instrument keys |  |

### Return type

[**models::GetMarketQuoteOptionGreekResponseV3**](GetMarketQuoteOptionGreekResponseV3.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

