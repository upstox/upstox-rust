# \PostTradeApi

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_trades_by_date_range**](PostTradeApi.md#get_trades_by_date_range) | **GET** /v2/charges/historical-trades | Get historical trades



## get_trades_by_date_range

> models::TradeHistoryResponse get_trades_by_date_range(start_date, end_date, page_number, page_size, segment)
Get historical trades

This API retrieves the trade history for a specified time interval.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**start_date** | **String** | Date from which trade history needs to be fetched. Date in YYYY-mm-dd format | [required] |
**end_date** | **String** | Date till which history needs needs to be fetched. Date in YYYY-mm-dd format | [required] |
**page_number** | **i32** | Page number for which you want to fetch trade history  | [required] |
**page_size** | **i32** | How many records you want for a page  | [required] |
**segment** | Option<**String**> | Segment for which data is requested can be from the following options EQ - Equity,   FO - Futures and Options,   COM  - Commodity,   CD - Currency Derivatives MF - Mutual Funds |  |[default to ]

### Return type

[**models::TradeHistoryResponse**](TradeHistoryResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]

