# \HistoryV3Api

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_historical_candle_data

> models::GetHistoricalCandleResponse get_historical_candle_data(instrument_key, unit, interval, to_date)
Historical candle data

Get OHLC values for all instruments for the present trading day with expanded interval options.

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_intra_day_candle_data

> models::GetIntraDayCandleResponse get_intra_day_candle_data(instrument_key, unit, interval)
Intra day candle data

Get OHLC values for all instruments for the present trading day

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]

