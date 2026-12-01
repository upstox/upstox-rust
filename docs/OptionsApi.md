# \OptionsApi

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_option_contracts**](OptionsApi.md#get_option_contracts) | **GET** /v2/option/contract | Get option contracts
[**get_put_call_option_chain**](OptionsApi.md#get_put_call_option_chain) | **GET** /v2/option/chain | Get option chain



## get_option_contracts

> models::GetOptionContractResponse get_option_contracts(instrument_key, expiry_date)
Get option contracts

This API provides the functionality to retrieve the option contracts

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_key** | **String** | Instrument key for an underlying symbol | [required] |
**expiry_date** | Option<**String**> | Expiry date in format: YYYY-mm-dd |  |

### Return type

[**models::GetOptionContractResponse**](GetOptionContractResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_put_call_option_chain

> models::GetOptionChainResponse get_put_call_option_chain(instrument_key, expiry_date)
Get option chain

This API provides the functionality to retrieve the option chain

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_key** | **String** | Instrument key for an underlying symbol | [required] |
**expiry_date** | **String** | Expiry date in format: YYYY-mm-dd | [required] |

### Return type

[**models::GetOptionChainResponse**](GetOptionChainResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]

