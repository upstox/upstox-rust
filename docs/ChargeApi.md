# \ChargeApi

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_brokerage**](ChargeApi.md#get_brokerage) | **GET** /v2/charges/brokerage | Brokerage details
[**post_margin**](ChargeApi.md#post_margin) | **POST** /v2/charges/margin | Calculate Margin



## get_brokerage

> models::GetBrokerageResponse get_brokerage(instrument_token, quantity, product, transaction_type, price)
Brokerage details

Compute Brokerage Charges

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_token** | **String** | Key of the instrument | [required] |
**quantity** | **i32** | Quantity with which the order is to be placed | [required] |
**product** | **String** | Product with which the order is to be placed | [required] |
**transaction_type** | **String** | Indicates whether its a BUY or SELL order | [required] |
**price** | **f64** | Price with which the order is to be placed | [required] |

### Return type

[**models::GetBrokerageResponse**](GetBrokerageResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## post_margin

> models::PostMarginResponse post_margin(margin_request)
Calculate Margin

Compute Margin

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**margin_request** | [**MarginRequest**](MarginRequest.md) |  | [required] |

### Return type

[**models::PostMarginResponse**](PostMarginResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]

