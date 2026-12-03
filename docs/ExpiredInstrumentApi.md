# upstox_client::apis::expired_instrument_api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_expired_future_contracts**](ExpiredInstrumentApi.md#get_expired_future_contracts) | **GET** /v2/expired-instruments/future/contract | Expired instruments - Get future contracts
[**get_expired_historical_candle_data**](ExpiredInstrumentApi.md#get_expired_historical_candle_data) | **GET** /v2/expired-instruments/historical-candle/{expired_instrument_key}/{interval}/{to_date}/{from_date} | Expired Historical candle data
[**get_expired_option_contracts**](ExpiredInstrumentApi.md#get_expired_option_contracts) | **GET** /v2/expired-instruments/option/contract | Get expired option contracts
[**get_expiries**](ExpiredInstrumentApi.md#get_expiries) | **GET** /v2/expired-instruments/expiries | Expired instruments - Get expiries



## get_expired_future_contracts

> models::GetExpiredFuturesContractResponse get_expired_future_contracts(instrument_key, expiry_date)

Expired instruments - Get future contracts

This API provides the functionality to retrieve expired future contracts for a given instrument key and expiry date.

### Example

```rust
use upstox_client::apis::expired_instrument_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let instrument_key = "instrument_key_example"; // &str
    let expiry_date = "expiry_date_example"; // &str

    // Expired instruments - Get future contracts
    match expired_instrument_api::get_expired_future_contracts(&configuration, instrument_key, expiry_date).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling expired_instrument_api::get_expired_future_contracts: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_key** | **String** | Instrument Key of asset | [required] |
**expiry_date** | **String** | Expiry date of the instrument | [required] |

### Return type

[**models::GetExpiredFuturesContractResponse**](GetExpiredFuturesContractResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_expired_historical_candle_data

> models::GetHistoricalCandleResponse get_expired_historical_candle_data(expired_instrument_key, interval, to_date, from_date)

Expired Historical candle data

Get Expired OHLC values for all instruments across various timeframes. Expired Historical data can be fetched for the following durations. 1minute: last 1 month candles till endDate 30minute: last 1 year candles till endDate day: last 1 year candles till endDate week: last 10 year candles till endDate month: last 10 year candles till endDate

### Example

```rust
use upstox_client::apis::expired_instrument_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let expired_instrument_key = "expired_instrument_key_example"; // &str
    let interval = "interval_example"; // &str
    let to_date = "to_date_example"; // &str
    let from_date = "from_date_example"; // &str

    // Expired Historical candle data
    match expired_instrument_api::get_expired_historical_candle_data(&configuration, expired_instrument_key, interval, to_date, from_date).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling expired_instrument_api::get_expired_historical_candle_data: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**expired_instrument_key** | **String** | Expired Instrument Key of asset | [required] |
**interval** | **String** | Interval to get expired ohlc data | [required] |
**to_date** | **String** | to date | [required] |
**from_date** | **String** | from date | [required] |

### Return type

[**models::GetHistoricalCandleResponse**](GetHistoricalCandleResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_expired_option_contracts

> models::GetOptionContractResponse get_expired_option_contracts(instrument_key, expiry_date)

Get expired option contracts

This API provides the functionality to retrieve the expired option contracts

### Example

```rust
use upstox_client::apis::expired_instrument_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let instrument_key = "instrument_key_example"; // &str
    let expiry_date = "expiry_date_example"; // &str

    // Get expired option contracts
    match expired_instrument_api::get_expired_option_contracts(&configuration, instrument_key, expiry_date).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling expired_instrument_api::get_expired_option_contracts: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_key** | **String** | Instrument key for an underlying symbol | [required] |
**expiry_date** | **String** | Expiry date in format: YYYY-mm-dd | [required] |

### Return type

[**models::GetOptionContractResponse**](GetOptionContractResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_expiries

> models::GetExpiriesResponse get_expiries(instrument_key)

Expired instruments - Get expiries

This API provides the functionality to retrieve expiry dates for a given instrument key.

### Example

```rust
use upstox_client::apis::expired_instrument_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let instrument_key = "instrument_key_example"; // &str

    // Expired instruments - Get expiries
    match expired_instrument_api::get_expiries(&configuration, instrument_key).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling expired_instrument_api::get_expiries: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_key** | **String** | Instrument Key of asset | [required] |

### Return type

[**models::GetExpiriesResponse**](GetExpiriesResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

