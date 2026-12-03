# upstox_client::apis::market_holidays_and_timings_api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_exchange_timings**](MarketHolidaysAndTimingsApi.md#get_exchange_timings) | **GET** /v2/market/timings/{date} | Get Exchange Timings on particular date
[**get_holiday**](MarketHolidaysAndTimingsApi.md#get_holiday) | **GET** /v2/market/holidays/{date} | Get Holiday on particular date
[**get_holidays**](MarketHolidaysAndTimingsApi.md#get_holidays) | **GET** /v2/market/holidays | Get Holiday list of current year
[**get_market_status**](MarketHolidaysAndTimingsApi.md#get_market_status) | **GET** /v2/market/status/{exchange} | Get Market status for particular exchange



## get_exchange_timings

> models::GetExchangeTimingResponse get_exchange_timings(date)

Get Exchange Timings on particular date

This API provides the functionality to retrieve the exchange timings on particular date

### Example

```rust
use upstox_client::apis::market_holidays_and_timings_api;
use upstox_client::apis::configuration::Configuration;

#[tokio::main]
async fn main() {
    let configuration = Configuration::new();
    let date = "date_example"; // &str

    // Get Exchange Timings on particular date
    match market_holidays_and_timings_api::get_exchange_timings(&configuration, date).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_exchange_timings: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**date** | **String** |  | [required] |

### Return type

[**models::GetExchangeTimingResponse**](GetExchangeTimingResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_holiday

> models::GetHolidayResponse get_holiday(date)

Get Holiday on particular date

This API provides the functionality to retrieve the holiday on particular date

### Example

```rust
use upstox_client::apis::market_holidays_and_timings_api;
use upstox_client::apis::configuration::Configuration;

#[tokio::main]
async fn main() {
    let configuration = Configuration::new();
    let date = "date_example"; // &str

    // Get Holiday on particular date
    match market_holidays_and_timings_api::get_holiday(&configuration, date).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_holiday: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**date** | **String** |  | [required] |

### Return type

[**models::GetHolidayResponse**](GetHolidayResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_holidays

> models::GetHolidayResponse get_holidays()

Get Holiday list of current year

This API provides the functionality to retrieve the holiday list of current year

### Example

```rust
use upstox_client::apis::market_holidays_and_timings_api;
use upstox_client::apis::configuration::Configuration;

#[tokio::main]
async fn main() {
    let configuration = Configuration::new();

    // Get Holiday list of current year
    match market_holidays_and_timings_api::get_holidays(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_holidays: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetHolidayResponse**](GetHolidayResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_market_status

> models::GetMarketStatusResponse get_market_status(exchange)

Get Market status for particular exchange

This API provides the functionality to retrieve the market status for particular exchange

### Example

```rust
use upstox_client::apis::market_holidays_and_timings_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let exchange = "exchange_example"; // &str

    // Get Market status for particular exchange
    match market_holidays_and_timings_api::get_market_status(&configuration, exchange).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_market_status: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**exchange** | **String** |  | [required] |

### Return type

[**models::GetMarketStatusResponse**](GetMarketStatusResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

