# \WebsocketApi

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_market_data_feed**](WebsocketApi.md#get_market_data_feed) | **GET** /v2/feed/market-data-feed | Market Data Feed
[**get_market_data_feed_authorize**](WebsocketApi.md#get_market_data_feed_authorize) | **GET** /v2/feed/market-data-feed/authorize | Market Data Feed Authorize
[**get_market_data_feed_authorize_v3**](WebsocketApi.md#get_market_data_feed_authorize_v3) | **GET** /v3/feed/market-data-feed/authorize | Market Data Feed Authorize (V3)
[**get_market_data_feed_v3**](WebsocketApi.md#get_market_data_feed_v3) | **GET** /v3/feed/market-data-feed | Market Data Feed (V3)
[**get_portfolio_stream_feed**](WebsocketApi.md#get_portfolio_stream_feed) | **GET** /v2/feed/portfolio-stream-feed | Portfolio Stream Feed
[**get_portfolio_stream_feed_authorize**](WebsocketApi.md#get_portfolio_stream_feed_authorize) | **GET** /v2/feed/portfolio-stream-feed/authorize | Portfolio Stream Feed Authorize



## get_market_data_feed

> get_market_data_feed()
Market Data Feed

 This API redirects the client to the respective socket endpoint to receive Market updates.

### Parameters

This endpoint does not need any parameter.

### Return type

 (empty response body)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_market_data_feed_authorize

> models::WebsocketAuthRedirectResponse get_market_data_feed_authorize()
Market Data Feed Authorize

This API provides the functionality to retrieve the socket endpoint URI for Market updates.

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::WebsocketAuthRedirectResponse**](WebsocketAuthRedirectResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_market_data_feed_authorize_v3

> models::WebsocketAuthRedirectResponse get_market_data_feed_authorize_v3()
Market Data Feed Authorize (V3)

This API provides the functionality to retrieve the socket endpoint URI for Market updates.

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::WebsocketAuthRedirectResponse**](WebsocketAuthRedirectResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_market_data_feed_v3

> get_market_data_feed_v3()
Market Data Feed (V3)

 This API redirects the client to the respective socket endpoint to receive Market updates.

### Parameters

This endpoint does not need any parameter.

### Return type

 (empty response body)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_portfolio_stream_feed

> get_portfolio_stream_feed(update_types)
Portfolio Stream Feed

This API redirects the client to the respective socket endpoint to receive Portfolio updates.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**update_types** | Option<**String**> | Identifiers separated by commas denote the types of updates to receive. |  |

### Return type

 (empty response body)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_portfolio_stream_feed_authorize

> models::WebsocketAuthRedirectResponse get_portfolio_stream_feed_authorize(update_types)
Portfolio Stream Feed Authorize

 This API provides the functionality to retrieve the socket endpoint URI for Portfolio updates.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**update_types** | Option<**String**> | Identifiers separated by commas denote the types of updates to receive. |  |

### Return type

[**models::WebsocketAuthRedirectResponse**](WebsocketAuthRedirectResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]

