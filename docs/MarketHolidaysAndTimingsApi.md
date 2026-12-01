# \MarketHolidaysAndTimingsApi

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_dii_data

> models::AnalyticsResponse get_dii_data(data_type, interval, from)
Get DII Data

Fetches DII activity data for the given interval.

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_exchange_timings

> models::GetExchangeTimingResponse get_exchange_timings(date)
Get Exchange Timings on particular date

This API provides the functionality to retrieve the exchange timings on particular date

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_fii_data

> models::AnalyticsResponse get_fii_data(data_type, interval, from)
Get FII Data

Fetches FII activity data for the given data type and interval.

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_holiday

> models::GetHolidayResponse get_holiday(date)
Get Holiday on particular date

This API provides the functionality to retrieve the holiday on particular date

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_holidays

> models::GetHolidayResponse get_holidays()
Get Holiday list of current year

This API provides the functionality to retrieve the holiday list of current year

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetHolidayResponse**](GetHolidayResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_market_status

> models::GetMarketStatusResponse get_market_status(exchange)
Get Market status for particular exchange

This API provides the functionality to retrieve the market status for particular exchange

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_max_pain_data

> models::AnalyticsResponse get_max_pain_data(instrument_key, expiry, date, bucket_interval)
Get Max Pain Data

Fetches Max Pain data for the given instrument key, expiry, date and bucket interval.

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_oi_data

> models::AnalyticsResponse get_oi_data(instrument_key, expiry, date)
Get OI Data

Fetches OI data for the given instrument key, expiry and date.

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_pcr_data

> models::AnalyticsResponse get_pcr_data(instrument_key, expiry, date, bucket_interval)
Get PCR Data

Fetches PCR (Put-Call Ratio) data for the given instrument key, expiry, date and bucket interval.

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_smartlist_futures

> models::AnalyticsResponse get_smartlist_futures(asset_type, category, page_number, page_size)
Get Smartlist Futures

Fetches the smartlist of futures for the given asset type and category.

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_smartlist_mtf

> models::AnalyticsResponse get_smartlist_mtf(page_number, page_size)
Get Smartlist MTF

Fetches the smartlist of MTF (Margin Trade Funding) stocks. Prices are enriched with live LTP data.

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_smartlist_options

> models::AnalyticsResponse get_smartlist_options(asset_type, category, page_number, page_size)
Get Smartlist Options

Fetches the smartlist of options for the given asset type and category.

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]

