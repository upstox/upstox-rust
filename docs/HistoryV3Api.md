# upstox_client::apis::history_v3_api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_historical_candle_data_range**](HistoryV3Api.md#get_historical_candle_data_range) | **GET** /v3/historical-candle/{instrumentKey}/{unit}/{interval}/{to_date}/{from_date} | Historical candle data
[**get_historical_candle_data**](HistoryV3Api.md#get_historical_candle_data) | **GET** /v3/historical-candle/{instrumentKey}/{unit}/{interval}/{to_date} | Historical candle data
[**get_intra_day_candle_data**](HistoryV3Api.md#get_intra_day_candle_data) | **GET** /v3/historical-candle/intraday/{instrumentKey}/{unit}/{interval} | Intra day candle data



## get_historical_candle_data_range

> models::GetHistoricalCandleResponse get_historical_candle_data_range(instrument_key, unit, interval, to_date, from_date)

Historical candle data

Get OHLC values for all instruments for the present trading day with expanded interval options

### Example

```rust
use upstox_client::apis::history_v3_api;
use upstox_client::apis::configuration::Configuration;

#[tokio::main]
async fn main() {
    let configuration = Configuration::new();
    let instrument_key = "instrument_key_example"; // &str
    let unit = "unit_example"; // &str
    let interval = 56; // i32
    let to_date = "to_date_example"; // &str
    let from_date = "from_date_example"; // &str

    // Historical candle data
    match history_v3_api::get_historical_candle_data_range(&configuration, instrument_key, unit, interval, to_date, from_date).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling history_v3_api::get_historical_candle_data_range: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_key** | **String** |  | [required] |
**unit** | **String** |  | [required] |
**interval** | **i32** |  | [required] |
**to_date** | **String** |  | [required] |
**from_date** | **String** |  | [required] |

### Return type

[**models::GetHistoricalCandleResponse**](GetHistoricalCandleResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_historical_candle_data

> models::GetHistoricalCandleResponse get_historical_candle_data(instrument_key, unit, interval, to_date)

Historical candle data

Get OHLC values for all instruments for the present trading day with expanded interval options.

### Example

```rust
use upstox_client::apis::history_v3_api;
use upstox_client::apis::configuration::Configuration;

#[tokio::main]
async fn main() {
    let configuration = Configuration::new();
    let instrument_key = "instrument_key_example"; // &str
    let unit = "unit_example"; // &str
    let interval = 56; // i32
    let to_date = "to_date_example"; // &str

    // Historical candle data
    match history_v3_api::get_historical_candle_data(&configuration, instrument_key, unit, interval, to_date).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling history_v3_api::get_historical_candle_data: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_key** | **String** |  | [required] |
**unit** | **String** |  | [required] |
**interval** | **i32** |  | [required] |
**to_date** | **String** |  | [required] |

### Return type

[**models::GetHistoricalCandleResponse**](GetHistoricalCandleResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_intra_day_candle_data

> models::GetIntraDayCandleResponse get_intra_day_candle_data(instrument_key, unit, interval)

Intra day candle data

Get OHLC values for all instruments for the present trading day

### Example

```rust
use upstox_client::apis::history_v3_api;
use upstox_client::apis::configuration::Configuration;

#[tokio::main]
async fn main() {
    let configuration = Configuration::new();
    let instrument_key = "instrument_key_example"; // &str
    let unit = "unit_example"; // &str
    let interval = 56; // i32

    // Intra day candle data
    match history_v3_api::get_intra_day_candle_data(&configuration, instrument_key, unit, interval).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling history_v3_api::get_intra_day_candle_data: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_key** | **String** |  | [required] |
**unit** | **String** |  | [required] |
**interval** | **i32** |  | [required] |

### Return type

[**models::GetIntraDayCandleResponse**](GetIntraDayCandleResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

