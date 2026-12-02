# upstox_client::apis::market_holidays_and_timings_api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_change_oi_data**](MarketHolidaysAndTimingsApi.md#get_change_oi_data) | **GET** /v2/market/change-oi | Get Change in OI Data
[**get_dii_data**](MarketHolidaysAndTimingsApi.md#get_dii_data) | **GET** /v2/market/dii | Get DII Data
[**get_exchange_timings**](MarketHolidaysAndTimingsApi.md#get_exchange_timings) | **GET** /v2/market/timings/{date} | Get Exchange Timings on particular date
[**get_fii_data**](MarketHolidaysAndTimingsApi.md#get_fii_data) | **GET** /v2/market/fii | Get FII Data
[**get_holiday**](MarketHolidaysAndTimingsApi.md#get_holiday) | **GET** /v2/market/holidays/{date} | Get Holiday on particular date
[**get_holidays**](MarketHolidaysAndTimingsApi.md#get_holidays) | **GET** /v2/market/holidays | Get Holiday list of current year
[**get_market_status**](MarketHolidaysAndTimingsApi.md#get_market_status) | **GET** /v2/market/status/{exchange} | Get Market status for particular exchange
[**get_max_pain_data**](MarketHolidaysAndTimingsApi.md#get_max_pain_data) | **GET** /v2/market/max-pain | Get Max Pain Data
[**get_oi_data**](MarketHolidaysAndTimingsApi.md#get_oi_data) | **GET** /v2/market/oi | Get OI Data
[**get_pcr_data**](MarketHolidaysAndTimingsApi.md#get_pcr_data) | **GET** /v2/market/pcr | Get PCR Data
[**get_smartlist_futures**](MarketHolidaysAndTimingsApi.md#get_smartlist_futures) | **GET** /v2/market/smartlist/futures | Get Smartlist Futures
[**get_smartlist_mtf**](MarketHolidaysAndTimingsApi.md#get_smartlist_mtf) | **GET** /v2/market/smartlist/mtf | Get Smartlist MTF
[**get_smartlist_options**](MarketHolidaysAndTimingsApi.md#get_smartlist_options) | **GET** /v2/market/smartlist/options | Get Smartlist Options



## get_change_oi_data

> models::AnalyticsResponse get_change_oi_data(instrument_key, expiry, date, interval)

Get Change in OI Data

Fetches change in OI data for the given instrument key, expiry, date and interval.

### Example

```rust
use upstox_client::apis::market_holidays_and_timings_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let instrument_key = "instrument_key_example"; // &str
    let expiry = "expiry_example"; // &str
    let date = "date_example"; // &str
    let interval = 56; // i32

    // Get Change in OI Data
    match market_holidays_and_timings_api::get_change_oi_data(&configuration, instrument_key, expiry, date, interval).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_change_oi_data: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_key** | **String** | Underlying asset instrument key | [required] |
**expiry** | **String** | Expiry date in YYYY-MM-DD format | [required] |
**date** | **String** | Date in YYYY-MM-DD format for which change OI data is required | [required] |
**interval** | **i32** | Number of days for which difference in OI is required | [required] |

### Return type

[**models::AnalyticsResponse**](AnalyticsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_dii_data

> models::AnalyticsResponse get_dii_data(data_type, interval, from)

Get DII Data

Fetches DII activity data for the given interval.

### Example

```rust
use upstox_client::apis::market_holidays_and_timings_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let data_type = "data_type_example"; // &str
    let interval = "interval_example"; // &str
    let from = Some("from_example"); // Option<&str> (optional)

    // Get DII Data
    match market_holidays_and_timings_api::get_dii_data(&configuration, data_type, interval, from).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_dii_data: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**data_type** | **String** | Data type. Allowed value: NSE_EQ|CASH | [required] |
**interval** | **String** | Interval. Allowed values: 1D, 1M | [required] |
**from** | Option<**String**> | Start date in YYYY-MM-DD format (optional) |  |

### Return type

[**models::AnalyticsResponse**](AnalyticsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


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


## get_fii_data

> models::AnalyticsResponse get_fii_data(data_type, interval, from)

Get FII Data

Fetches FII activity data for the given data type and interval.

### Example

```rust
use upstox_client::apis::market_holidays_and_timings_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let data_type = "data_type_example"; // &str
    let interval = "interval_example"; // &str
    let from = Some("from_example"); // Option<&str> (optional)

    // Get FII Data
    match market_holidays_and_timings_api::get_fii_data(&configuration, data_type, interval, from).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_fii_data: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**data_type** | **String** | Data type. Allowed values: NSE_FO|INDEX_FUTURES, NSE_FO|STOCK_FUTURES, NSE_FO|INDEX_OPTIONS, NSE_FO|STOCK_OPTIONS, NSE_EQ|CASH | [required] |
**interval** | **String** | Interval. Allowed values: 1D, 1M | [required] |
**from** | Option<**String**> | Start date in YYYY-MM-DD format (optional) |  |

### Return type

[**models::AnalyticsResponse**](AnalyticsResponse.md)

### Authorization

OAUTH2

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


## get_max_pain_data

> models::AnalyticsResponse get_max_pain_data(instrument_key, expiry, date, bucket_interval)

Get Max Pain Data

Fetches Max Pain data for the given instrument key, expiry, date and bucket interval.

### Example

```rust
use upstox_client::apis::market_holidays_and_timings_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let instrument_key = "instrument_key_example"; // &str
    let expiry = "expiry_example"; // &str
    let date = "date_example"; // &str
    let bucket_interval = 56; // i32

    // Get Max Pain Data
    match market_holidays_and_timings_api::get_max_pain_data(&configuration, instrument_key, expiry, date, bucket_interval).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_max_pain_data: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_key** | **String** | Underlying asset instrument key | [required] |
**expiry** | **String** | Expiry date in YYYY-MM-DD format | [required] |
**date** | **String** | Date in YYYY-MM-DD format for which Max Pain data is required | [required] |
**bucket_interval** | **i32** | Bucket interval in minutes for the insights list | [required] |

### Return type

[**models::AnalyticsResponse**](AnalyticsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_oi_data

> models::AnalyticsResponse get_oi_data(instrument_key, expiry, date)

Get OI Data

Fetches OI data for the given instrument key, expiry and date.

### Example

```rust
use upstox_client::apis::market_holidays_and_timings_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let instrument_key = "instrument_key_example"; // &str
    let expiry = "expiry_example"; // &str
    let date = "date_example"; // &str

    // Get OI Data
    match market_holidays_and_timings_api::get_oi_data(&configuration, instrument_key, expiry, date).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_oi_data: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_key** | **String** | Underlying asset instrument key | [required] |
**expiry** | **String** | Expiry date in YYYY-MM-DD format | [required] |
**date** | **String** | Date in YYYY-MM-DD format for which OI data is required | [required] |

### Return type

[**models::AnalyticsResponse**](AnalyticsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_pcr_data

> models::AnalyticsResponse get_pcr_data(instrument_key, expiry, date, bucket_interval)

Get PCR Data

Fetches PCR (Put-Call Ratio) data for the given instrument key, expiry, date and bucket interval.

### Example

```rust
use upstox_client::apis::market_holidays_and_timings_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let instrument_key = "instrument_key_example"; // &str
    let expiry = "expiry_example"; // &str
    let date = "date_example"; // &str
    let bucket_interval = 56; // i32

    // Get PCR Data
    match market_holidays_and_timings_api::get_pcr_data(&configuration, instrument_key, expiry, date, bucket_interval).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_pcr_data: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_key** | **String** | Underlying asset instrument key | [required] |
**expiry** | **String** | Expiry date in YYYY-MM-DD format | [required] |
**date** | **String** | Date in YYYY-MM-DD format for which PCR data is required | [required] |
**bucket_interval** | **i32** | Bucket interval in minutes for the insights list | [required] |

### Return type

[**models::AnalyticsResponse**](AnalyticsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_smartlist_futures

> models::AnalyticsResponse get_smartlist_futures(asset_type, category, page_number, page_size)

Get Smartlist Futures

Fetches the smartlist of futures for the given asset type and category.

### Example

```rust
use upstox_client::apis::market_holidays_and_timings_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let asset_type = Some("asset_type_example"); // Option<&str> (optional)
    let category = Some("category_example"); // Option<&str> (optional)
    let page_number = Some(56); // Option<i32> (optional)
    let page_size = Some(56); // Option<i32> (optional)

    // Get Smartlist Futures
    match market_holidays_and_timings_api::get_smartlist_futures(&configuration, asset_type, category, page_number, page_size).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_smartlist_futures: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**asset_type** | Option<**String**> | Asset type. Allowed values: INDEX, STOCK, COMMODITY |  |
**category** | Option<**String**> | Category. Allowed values: TOP_TRADED, MOST_ACTIVE, OI_GAINERS, OI_LOSERS, PRICE_GAINERS, PRICE_LOSERS, PREMIUM, DISCOUNT (COMMODITY supports only: TOP_TRADED, MOST_ACTIVE, OI_GAINERS, OI_LOSERS) |  |
**page_number** | Option<**i32**> | Page number (optional, 1-indexed) |  |
**page_size** | Option<**i32**> | Page size (optional, max 50) |  |

### Return type

[**models::AnalyticsResponse**](AnalyticsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_smartlist_mtf

> models::AnalyticsResponse get_smartlist_mtf(page_number, page_size)

Get Smartlist MTF

Fetches the smartlist of MTF (Margin Trade Funding) stocks. Prices are enriched with live LTP data.

### Example

```rust
use upstox_client::apis::market_holidays_and_timings_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let page_number = Some(56); // Option<i32> (optional)
    let page_size = Some(56); // Option<i32> (optional)

    // Get Smartlist MTF
    match market_holidays_and_timings_api::get_smartlist_mtf(&configuration, page_number, page_size).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_smartlist_mtf: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_number** | Option<**i32**> | Page number (optional, 1-indexed) |  |
**page_size** | Option<**i32**> | Page size (optional, max 50) |  |

### Return type

[**models::AnalyticsResponse**](AnalyticsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_smartlist_options

> models::AnalyticsResponse get_smartlist_options(asset_type, category, page_number, page_size)

Get Smartlist Options

Fetches the smartlist of options for the given asset type and category.

### Example

```rust
use upstox_client::apis::market_holidays_and_timings_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let asset_type = Some("asset_type_example"); // Option<&str> (optional)
    let category = Some("category_example"); // Option<&str> (optional)
    let page_number = Some(56); // Option<i32> (optional)
    let page_size = Some(56); // Option<i32> (optional)

    // Get Smartlist Options
    match market_holidays_and_timings_api::get_smartlist_options(&configuration, asset_type, category, page_number, page_size).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling market_holidays_and_timings_api::get_smartlist_options: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**asset_type** | Option<**String**> | Asset type. Allowed values: INDEX, STOCK, COMMODITY |  |
**category** | Option<**String**> | Category. Allowed values: TOP_TRADED, MOST_ACTIVE, OI_GAINERS, OI_LOSERS, PRICE_GAINERS, PRICE_LOSERS, IV_GAINERS, IV_LOSERS, UNDER_5000, UNDER_10000 (COMMODITY supports only: TOP_TRADED, MOST_ACTIVE, OI_GAINERS, OI_LOSERS) |  |
**page_number** | Option<**i32**> | Page number (optional, 1-indexed) |  |
**page_size** | Option<**i32**> | Page size (optional, max 50) |  |

### Return type

[**models::AnalyticsResponse**](AnalyticsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

