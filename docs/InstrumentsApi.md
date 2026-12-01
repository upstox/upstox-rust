# \InstrumentsApi

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**search_instrument**](InstrumentsApi.md#search_instrument) | **GET** /v2/instruments/search | Search instruments



## search_instrument

> models::SearchInstrumentResponse search_instrument(query, exchanges, segments, instrument_types, expiry, atm_offset, page_number, records)
Search instruments

This API provides the functionality to retrieve the instrument details for searched query

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**query** | **String** | natural language query | [required] |
**exchanges** | Option<**String**> | Comma separated exchanges |  |
**segments** | Option<**String**> | Comma separated segments |  |
**instrument_types** | Option<**String**> | Comma separated instrument types |  |
**expiry** | Option<**String**> | expiry in format: yyyy-MM-dd |  |
**atm_offset** | Option<**i32**> | page number greater than or equal to 1 |  |
**page_number** | Option<**i32**> | ATM offset number for queries like ATM, ATM+1, ATM-1, etc. |  |[default to 1]
**records** | Option<**i32**> | no of records in a single page |  |[default to 10]

### Return type

[**models::SearchInstrumentResponse**](SearchInstrumentResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]

