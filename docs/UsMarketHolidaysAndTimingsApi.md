# upstox_client::apis::us_market_holidays_and_timings_api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_us_exchange_timings**](UsMarketHolidaysAndTimingsApi.md#get_us_exchange_timings) | **GET** /v2/us/market/timings/{date} | Get US market timings on a date
[**get_us_holiday**](UsMarketHolidaysAndTimingsApi.md#get_us_holiday) | **GET** /v2/us/market/holidays/{date} | Get US market holiday on a date
[**get_us_holidays**](UsMarketHolidaysAndTimingsApi.md#get_us_holidays) | **GET** /v2/us/market/holidays | Get US market holidays
[**get_us_market_status**](UsMarketHolidaysAndTimingsApi.md#get_us_market_status) | **GET** /v2/us/market/status | Get US market status



## get_us_exchange_timings

> models::GetUsExchangeTimingResponse get_us_exchange_timings(date)

Get US market timings on a date

Returns the US regular and overnight session times on the date, or an empty list when closed.

### Example

```rust
use upstox_client::apis::us_market_holidays_and_timings_api;
use upstox_client::apis::configuration::Configuration;

#[tokio::main]
async fn main() {
    let configuration = Configuration::new();
    let date = "date_example"; // &str

    // Get US market timings on a date
    match us_market_holidays_and_timings_api::get_us_exchange_timings(&configuration, date).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling us_market_holidays_and_timings_api::get_us_exchange_timings: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**date** | **String** |  | [required] |

### Return type

[**models::GetUsExchangeTimingResponse**](GetUsExchangeTimingResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_us_holiday

> models::GetUsHolidayResponse get_us_holiday(date)

Get US market holiday on a date

Returns the US market holiday on the date, or an empty list.

### Example

```rust
use upstox_client::apis::us_market_holidays_and_timings_api;
use upstox_client::apis::configuration::Configuration;

#[tokio::main]
async fn main() {
    let configuration = Configuration::new();
    let date = "date_example"; // &str

    // Get US market holiday on a date
    match us_market_holidays_and_timings_api::get_us_holiday(&configuration, date).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling us_market_holidays_and_timings_api::get_us_holiday: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**date** | **String** |  | [required] |

### Return type

[**models::GetUsHolidayResponse**](GetUsHolidayResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_us_holidays

> models::GetUsHolidayResponse get_us_holidays()

Get US market holidays

Returns the US market holidays of the current year.

### Example

```rust
use upstox_client::apis::us_market_holidays_and_timings_api;
use upstox_client::apis::configuration::Configuration;

#[tokio::main]
async fn main() {
    let configuration = Configuration::new();

    // Get US market holidays
    match us_market_holidays_and_timings_api::get_us_holidays(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling us_market_holidays_and_timings_api::get_us_holidays: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetUsHolidayResponse**](GetUsHolidayResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_us_market_status

> models::GetMarketStatusResponse get_us_market_status()

Get US market status

Returns the live status of the US market.

### Example

```rust
use upstox_client::apis::us_market_holidays_and_timings_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // Get US market status
    match us_market_holidays_and_timings_api::get_us_market_status(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling us_market_holidays_and_timings_api::get_us_market_status: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetMarketStatusResponse**](GetMarketStatusResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

