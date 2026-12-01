# \TradeProfitAndLossApi

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_profit_and_loss_charges**](TradeProfitAndLossApi.md#get_profit_and_loss_charges) | **GET** /v2/trade/profit-loss/charges | Get profit and loss on trades
[**get_trade_wise_profit_and_loss_data**](TradeProfitAndLossApi.md#get_trade_wise_profit_and_loss_data) | **GET** /v2/trade/profit-loss/data | Get Trade-wise Profit and Loss Report Data
[**get_trade_wise_profit_and_loss_meta_data**](TradeProfitAndLossApi.md#get_trade_wise_profit_and_loss_meta_data) | **GET** /v2/trade/profit-loss/metadata | Get profit and loss meta data on trades



## get_profit_and_loss_charges

> models::GetProfitAndLossChargesResponse get_profit_and_loss_charges(segment, financial_year, from_date, to_date)
Get profit and loss on trades

This API gives the charges incurred by users for their trades

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**segment** | **String** | Segment for which data is requested can be from the following options EQ - Equity,   FO - Futures and Options,   COM  - Commodity,   CD - Currency Derivatives | [required] |
**financial_year** | **String** | Financial year for which data has been requested. Concatenation of last 2 digits of from year and to year Sample:for 2021-2022, financial_year will be 2122 | [required] |
**from_date** | Option<**String**> | Date from which data needs to be fetched. from_date and to_date should fall under the same financial year as mentioned in financial_year attribute. Date in dd-mm-yyyy format |  |
**to_date** | Option<**String**> | Date till which data needs to be fetched. from_date and to_date should fall under the same financial year as mentioned in financial_year attribute. Date in dd-mm-yyyy format |  |

### Return type

[**models::GetProfitAndLossChargesResponse**](GetProfitAndLossChargesResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_trade_wise_profit_and_loss_data

> models::GetTradeWiseProfitAndLossDataResponse get_trade_wise_profit_and_loss_data(segment, financial_year, page_number, page_size, from_date, to_date)
Get Trade-wise Profit and Loss Report Data

This API gives the data of the realised Profit and Loss report requested by a user

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**segment** | **String** | Segment for which data is requested can be from the following options EQ - Equity,   FO - Futures and Options,   COM  - Commodity,   CD - Currency Derivatives | [required] |
**financial_year** | **String** | Financial year for which data has been requested. Concatenation of last 2 digits of from year and to year Sample:for 2021-2022, financial_year will be 2122 | [required] |
**page_number** | **i32** | Page Number, the pages are starting from 1 | [required] |
**page_size** | **i32** | Page size for pagination. The maximum page size value is obtained from P and L report metadata API. | [required] |
**from_date** | Option<**String**> | Date from which data needs to be fetched. from_date and to_date should fall under the same financial year as mentioned in financial_year attribute. Date in dd-mm-yyyy format |  |
**to_date** | Option<**String**> | Date till which data needs to be fetched. from_date and to_date should fall under the same financial year as mentioned in financial_year attribute. Date in dd-mm-yyyy format |  |

### Return type

[**models::GetTradeWiseProfitAndLossDataResponse**](GetTradeWiseProfitAndLossDataResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_trade_wise_profit_and_loss_meta_data

> models::GetTradeWiseProfitAndLossMetaDataResponse get_trade_wise_profit_and_loss_meta_data(segment, financial_year, from_date, to_date)
Get profit and loss meta data on trades

This API gives the data of the realised Profit and Loss report requested by a user

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**segment** | **String** | Segment for which data is requested can be from the following options EQ - Equity,   FO - Futures and Options,   COM  - Commodity,   CD - Currency Derivatives | [required] |
**financial_year** | **String** | Financial year for which data has been requested. Concatenation of last 2 digits of from year and to year Sample:for 2021-2022, financial_year will be 2122 | [required] |
**from_date** | Option<**String**> | Date from which data needs to be fetched. from_date and to_date should fall under the same financial year as mentioned in financial_year attribute. Date in dd-mm-yyyy format |  |
**to_date** | Option<**String**> | Date till which data needs to be fetched. from_date and to_date should fall under the same financial year as mentioned in financial_year attribute. Date in dd-mm-yyyy format |  |

### Return type

[**models::GetTradeWiseProfitAndLossMetaDataResponse**](GetTradeWiseProfitAndLossMetaDataResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]

