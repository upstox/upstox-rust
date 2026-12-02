# upstox_client::apis::websocket_api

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

### Example

```rust
use upstox_client::apis::websocket_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // Market Data Feed
    match websocket_api::get_market_data_feed(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling websocket_api::get_market_data_feed: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

 (empty response body)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_market_data_feed_authorize

> models::WebsocketAuthRedirectResponse get_market_data_feed_authorize()

Market Data Feed Authorize

This API provides the functionality to retrieve the socket endpoint URI for Market updates.

### Example

```rust
use upstox_client::apis::websocket_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // Market Data Feed Authorize
    match websocket_api::get_market_data_feed_authorize(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling websocket_api::get_market_data_feed_authorize: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::WebsocketAuthRedirectResponse**](WebsocketAuthRedirectResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_market_data_feed_authorize_v3

> models::WebsocketAuthRedirectResponse get_market_data_feed_authorize_v3()

Market Data Feed Authorize (V3)

This API provides the functionality to retrieve the socket endpoint URI for Market updates.

### Example

```rust
use upstox_client::apis::websocket_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // Market Data Feed Authorize (V3)
    match websocket_api::get_market_data_feed_authorize_v3(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling websocket_api::get_market_data_feed_authorize_v3: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::WebsocketAuthRedirectResponse**](WebsocketAuthRedirectResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_market_data_feed_v3

> get_market_data_feed_v3()

Market Data Feed (V3)

 This API redirects the client to the respective socket endpoint to receive Market updates.

### Example

```rust
use upstox_client::apis::websocket_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // Market Data Feed (V3)
    match websocket_api::get_market_data_feed_v3(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling websocket_api::get_market_data_feed_v3: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

 (empty response body)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_portfolio_stream_feed

> get_portfolio_stream_feed(update_types)

Portfolio Stream Feed

This API redirects the client to the respective socket endpoint to receive Portfolio updates.

### Example

```rust
use upstox_client::apis::websocket_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let update_types = Some("update_types_example"); // Option<&str> (optional)

    // Portfolio Stream Feed
    match websocket_api::get_portfolio_stream_feed(&configuration, update_types).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling websocket_api::get_portfolio_stream_feed: {e}"),
    }
}
```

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

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_portfolio_stream_feed_authorize

> models::WebsocketAuthRedirectResponse get_portfolio_stream_feed_authorize(update_types)

Portfolio Stream Feed Authorize

 This API provides the functionality to retrieve the socket endpoint URI for Portfolio updates.

### Example

```rust
use upstox_client::apis::websocket_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let update_types = Some("update_types_example"); // Option<&str> (optional)

    // Portfolio Stream Feed Authorize
    match websocket_api::get_portfolio_stream_feed_authorize(&configuration, update_types).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling websocket_api::get_portfolio_stream_feed_authorize: {e}"),
    }
}
```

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

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

