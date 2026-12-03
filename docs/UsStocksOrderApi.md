# upstox_client::apis::us_stocks_order_api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**cancel_us_order**](UsStocksOrderApi.md#cancel_us_order) | **DELETE** /v2/us/order/cancel | Cancel US stocks order
[**estimate_us_order**](UsStocksOrderApi.md#estimate_us_order) | **POST** /v2/us/order/estimate | Estimate US stocks order charges
[**get_us_order_book**](UsStocksOrderApi.md#get_us_order_book) | **GET** /v2/us/order/retrieve-all | Get US stocks order book
[**get_us_order_details**](UsStocksOrderApi.md#get_us_order_details) | **GET** /v2/us/order/details | Get US stocks order details
[**place_us_order**](UsStocksOrderApi.md#place_us_order) | **POST** /v2/us/order/place | Place US stocks order



## cancel_us_order

> models::UsOrderResponse cancel_us_order(order_id)

Cancel US stocks order

Cancels an open US stocks order.

### Example

```rust
use upstox_client::apis::us_stocks_order_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let order_id = "order_id_example"; // &str

    // Cancel US stocks order
    match us_stocks_order_api::cancel_us_order(&configuration, order_id).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling us_stocks_order_api::cancel_us_order: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**order_id** | **String** | The order id to cancel | [required] |

### Return type

[**models::UsOrderResponse**](UsOrderResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## estimate_us_order

> models::UsOrderEstimateResponse estimate_us_order(us_order_estimate_request)

Estimate US stocks order charges

Returns the brokerage, GST and US fees for an order before it is placed; nothing is placed. A market order is estimated at the price sent.

### Example

```rust
use upstox_client::apis::us_stocks_order_api;
use upstox_client::upstox;
use upstox_client::models;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let us_order_estimate_request = models::UsOrderEstimateRequest::default(); // models::UsOrderEstimateRequest

    // Estimate US stocks order charges
    match us_stocks_order_api::estimate_us_order(&configuration, us_order_estimate_request).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling us_stocks_order_api::estimate_us_order: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**us_order_estimate_request** | [**UsOrderEstimateRequest**](UsOrderEstimateRequest.md) |  | [required] |

### Return type

[**models::UsOrderEstimateResponse**](UsOrderEstimateResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_us_order_book

> models::UsOrderBookResponse get_us_order_book(tag)

Get US stocks order book

Returns the user's US stocks orders for the day, in every state; optionally only those with a tag.

### Example

```rust
use upstox_client::apis::us_stocks_order_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let tag = Some("tag_example"); // Option<&str> (optional)

    // Get US stocks order book
    match us_stocks_order_api::get_us_order_book(&configuration, tag).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling us_stocks_order_api::get_us_order_book: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**tag** | Option<**String**> | Return only orders placed with this tag; exact, case-sensitive match |  |

### Return type

[**models::UsOrderBookResponse**](UsOrderBookResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_us_order_details

> models::UsOrderDetailsResponse get_us_order_details(order_id)

Get US stocks order details

Returns the latest state of one US stocks order.

### Example

```rust
use upstox_client::apis::us_stocks_order_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let order_id = "order_id_example"; // &str

    // Get US stocks order details
    match us_stocks_order_api::get_us_order_details(&configuration, order_id).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling us_stocks_order_api::get_us_order_details: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**order_id** | **String** | The order id to fetch | [required] |

### Return type

[**models::UsOrderDetailsResponse**](UsOrderDetailsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## place_us_order

> models::UsOrderResponse place_us_order(us_place_order_request)

Place US stocks order

Places a market or limit order for a US stock, sized by quantity or by USD amount.

### Example

```rust
use upstox_client::apis::us_stocks_order_api;
use upstox_client::upstox;
use upstox_client::models;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let us_place_order_request = models::UsPlaceOrderRequest::default(); // models::UsPlaceOrderRequest

    // Place US stocks order
    match us_stocks_order_api::place_us_order(&configuration, us_place_order_request).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling us_stocks_order_api::place_us_order: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**us_place_order_request** | [**UsPlaceOrderRequest**](UsPlaceOrderRequest.md) |  | [required] |

### Return type

[**models::UsOrderResponse**](UsOrderResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

