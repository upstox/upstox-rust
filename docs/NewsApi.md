# \NewsApi

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_news**](NewsApi.md#get_news) | **GET** /v2/news | Get News



## get_news

> models::GetNewsResponse get_news(category, instrument_keys, page_number, page_size)
Get News

Fetches news articles for the given instrument keys, or the user's current positions or holdings.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**category** | **String** | Category of news to fetch. Allowed values: instrument_keys, positions, holdings | [required] |
**instrument_keys** | Option<**String**> | Comma-separated list of instrument keys. Required when category is instrument_keys. |  |
**page_number** | Option<**i32**> | Page number for pagination |  |[default to 1]
**page_size** | Option<**i32**> | Number of records per page |  |[default to 100]

### Return type

[**models::GetNewsResponse**](GetNewsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]

