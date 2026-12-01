# \UsMarketHolidaysAndTimingsApi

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_us_holiday

> models::GetUsHolidayResponse get_us_holiday(date)
Get US market holiday on a date

Returns the US market holiday on the date, or an empty list.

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_us_holidays

> models::GetUsHolidayResponse get_us_holidays()
Get US market holidays

Returns the US market holidays of the current year.

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetUsHolidayResponse**](GetUsHolidayResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_us_market_status

> models::GetMarketStatusResponse get_us_market_status()
Get US market status

Returns the live status of the US market.

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetMarketStatusResponse**](GetMarketStatusResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]

