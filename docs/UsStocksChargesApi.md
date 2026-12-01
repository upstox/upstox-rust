# \UsStocksChargesApi

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**calculate_us_margin**](UsStocksChargesApi.md#calculate_us_margin) | **POST** /v2/us/charges/margin | Calculate US stocks margin



## calculate_us_margin

> models::UsMarginResponse calculate_us_margin(us_margin_request)
Calculate US stocks margin

Returns the margin up to 20 orders require (trade value + brokerage + GST for a buy), the buying power available, any shortfall, and whether it is sufficient. Takes order estimate bodies; nothing is placed. A market order is valued at the last traded price. No leverage is offered on US stocks.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**us_margin_request** | [**UsMarginRequest**](UsMarginRequest.md) |  | [required] |

### Return type

[**models::UsMarginResponse**](UsMarginResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]

