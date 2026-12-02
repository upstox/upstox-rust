# upstox_client::apis::order_api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**cancel_multi_order**](OrderApi.md#cancel_multi_order) | **DELETE** /v2/order/multi/cancel | Cancel multi order
[**cancel_order**](OrderApi.md#cancel_order) | **DELETE** /v2/order/cancel | Cancel order
[**exit_positions**](OrderApi.md#exit_positions) | **POST** /v2/order/positions/exit | Exit all positions
[**get_order_book**](OrderApi.md#get_order_book) | **GET** /v2/order/retrieve-all | Get order book
[**get_order_details**](OrderApi.md#get_order_details) | **GET** /v2/order/history | Get order history
[**get_order_status**](OrderApi.md#get_order_status) | **GET** /v2/order/details | Get order details
[**get_trade_history**](OrderApi.md#get_trade_history) | **GET** /v2/order/trades/get-trades-for-day | Get trades
[**get_trades_by_order**](OrderApi.md#get_trades_by_order) | **GET** /v2/order/trades | Get trades for order
[**modify_order**](OrderApi.md#modify_order) | **PUT** /v2/order/modify | Modify order
[**place_multi_order**](OrderApi.md#place_multi_order) | **POST** /v2/order/multi/place | Place multi order
[**place_order**](OrderApi.md#place_order) | **POST** /v2/order/place | Place order



## cancel_multi_order

> models::CancelOrExitMultiOrderResponse cancel_multi_order(tag, segment, x_algo_name)

Cancel multi order

API to cancel all the open or pending orders which can be applied to both AMO and regular orders.

### Example

```rust
use upstox_client::apis::order_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let tag = Some("tag_example"); // Option<&str> (optional)
    let segment = Some("segment_example"); // Option<&str> (optional)
    let x_algo_name = Some("x_algo_name_example"); // Option<&str> (optional)

    // Cancel multi order
    match order_api::cancel_multi_order(&configuration, tag, segment, x_algo_name).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling order_api::cancel_multi_order: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**tag** | Option<**String**> | The tag associated with the orders for which the orders must be cancelled |  |
**segment** | Option<**String**> | The segment for which the orders must be cancelled |  |
**x_algo_name** | Option<**String**> | Algorithm name, used to track and manage orders |  |

### Return type

[**models::CancelOrExitMultiOrderResponse**](CancelOrExitMultiOrderResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## cancel_order

> models::CancelOrderResponse cancel_order(order_id, x_algo_name)

Cancel order

Cancel order API can be used for two purposes: Cancelling an open order which could be an AMO or a normal order It is also used to EXIT a CO or OCO(bracket order)

### Example

```rust
use upstox_client::apis::order_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let order_id = "order_id_example"; // &str
    let x_algo_name = Some("x_algo_name_example"); // Option<&str> (optional)

    // Cancel order
    match order_api::cancel_order(&configuration, order_id, x_algo_name).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling order_api::cancel_order: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**order_id** | **String** | The order ID for which the order must be cancelled | [required] |
**x_algo_name** | Option<**String**> | Algorithm name, used to track and manage orders |  |

### Return type

[**models::CancelOrderResponse**](CancelOrderResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## exit_positions

> models::CancelOrExitMultiOrderResponse exit_positions(tag, segment, x_algo_name)

Exit all positions

This API provides the functionality to exit all the positions 

### Example

```rust
use upstox_client::apis::order_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let tag = Some("tag_example"); // Option<&str> (optional)
    let segment = Some("segment_example"); // Option<&str> (optional)
    let x_algo_name = Some("x_algo_name_example"); // Option<&str> (optional)

    // Exit all positions
    match order_api::exit_positions(&configuration, tag, segment, x_algo_name).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling order_api::exit_positions: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**tag** | Option<**String**> | The tag associated with the positions for which the positions must be exit |  |
**segment** | Option<**String**> | The segment for which the positions must be exit |  |
**x_algo_name** | Option<**String**> | Algorithm name, used to track and manage orders |  |

### Return type

[**models::CancelOrExitMultiOrderResponse**](CancelOrExitMultiOrderResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_order_book

> models::GetOrderBookResponse get_order_book()

Get order book

This API provides the list of orders placed by the user. The orders placed by the user is transient for a day and is cleared by the end of the trading session. This API returns all states of the orders, namely, open, pending, and filled ones.

### Example

```rust
use upstox_client::apis::order_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // Get order book
    match order_api::get_order_book(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling order_api::get_order_book: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetOrderBookResponse**](GetOrderBookResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_order_details

> models::GetOrderResponse get_order_details(order_id, tag)

Get order history

This API provides the details of the particular order the user has placed. The orders placed by the user is transient for a day and are cleared by the end of the trading session. This API returns all states of the orders, namely, open, pending, and filled ones.  The order history can be requested either using order_id or tag.  If both the options are passed, the history of the order which precisely matches both the order_id and tag will be returned in the response.  If only the tag is passed, the history of all the associated orders which matches the tag will be shared in the response.

### Example

```rust
use upstox_client::apis::order_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let order_id = Some("order_id_example"); // Option<&str> (optional)
    let tag = Some("tag_example"); // Option<&str> (optional)

    // Get order history
    match order_api::get_order_details(&configuration, order_id, tag).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling order_api::get_order_details: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**order_id** | Option<**String**> | The order reference ID for which the order history is required |  |
**tag** | Option<**String**> | The unique tag of the order for which the order history is being requested |  |

### Return type

[**models::GetOrderResponse**](GetOrderResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_order_status

> models::GetOrderDetailsResponse get_order_status(order_id)

Get order details

This API provides the recent detail of the particular order the user has placed. The orders placed by the user is transient for a day and are cleared by the end of the trading session.\\n\\nThe order details can be requested using order_id.  

### Example

```rust
use upstox_client::apis::order_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let order_id = Some("order_id_example"); // Option<&str> (optional)

    // Get order details
    match order_api::get_order_status(&configuration, order_id).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling order_api::get_order_status: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**order_id** | Option<**String**> | The order reference ID for which the order details is required |  |

### Return type

[**models::GetOrderDetailsResponse**](GetOrderDetailsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_trade_history

> models::GetTradeResponse get_trade_history()

Get trades

Retrieve the trades executed for the day

### Example

```rust
use upstox_client::apis::order_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // Get trades
    match order_api::get_trade_history(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling order_api::get_trade_history: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetTradeResponse**](GetTradeResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_trades_by_order

> models::GetTradeResponse get_trades_by_order(order_id)

Get trades for order

Retrieve the trades executed for an order

### Example

```rust
use upstox_client::apis::order_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let order_id = "order_id_example"; // &str

    // Get trades for order
    match order_api::get_trades_by_order(&configuration, order_id).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling order_api::get_trades_by_order: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**order_id** | **String** | The order ID for which the order to get order trades | [required] |

### Return type

[**models::GetTradeResponse**](GetTradeResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## modify_order

> models::ModifyOrderResponse modify_order(modify_order_request, x_algo_name)

Modify order

This API allows you to modify an order. For modification orderId is mandatory. With orderId you need to send the optional parameter which needs to be modified. In case the optional parameters aren't sent, the default will be considered from the original order

### Example

```rust
use upstox_client::apis::order_api;
use upstox_client::upstox;
use upstox_client::models;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let modify_order_request = models::ModifyOrderRequest::default(); // models::ModifyOrderRequest
    let x_algo_name = Some("x_algo_name_example"); // Option<&str> (optional)

    // Modify order
    match order_api::modify_order(&configuration, modify_order_request, x_algo_name).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling order_api::modify_order: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**modify_order_request** | [**ModifyOrderRequest**](ModifyOrderRequest.md) |  | [required] |
**x_algo_name** | Option<**String**> | Algorithm name, used to track and manage orders |  |

### Return type

[**models::ModifyOrderResponse**](ModifyOrderResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## place_multi_order

> models::MultiOrderResponse place_multi_order(multi_order_request, origin, x_algo_name)

Place multi order

This API allows you to place multiple orders to the exchange via Upstox.

### Example

```rust
use upstox_client::apis::order_api;
use upstox_client::upstox;
use upstox_client::models;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let multi_order_request = vec![models::MultiOrderRequest::default()]; // Vec<models::MultiOrderRequest>
    let origin = Some("origin_example"); // Option<&str> (optional)
    let x_algo_name = Some("x_algo_name_example"); // Option<&str> (optional)

    // Place multi order
    match order_api::place_multi_order(&configuration, multi_order_request, origin, x_algo_name).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling order_api::place_multi_order: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**multi_order_request** | [**Vec<models::MultiOrderRequest>**](MultiOrderRequest.md) |  | [required] |
**origin** | Option<**String**> |  |  |
**x_algo_name** | Option<**String**> | Algorithm name, used to track and manage orders |  |

### Return type

[**models::MultiOrderResponse**](MultiOrderResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## place_order

> models::PlaceOrderResponse place_order(place_order_request, x_algo_name)

Place order

This API allows you to place an order to the exchange via Upstox.

### Example

```rust
use upstox_client::apis::order_api;
use upstox_client::upstox;
use upstox_client::models;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let place_order_request = models::PlaceOrderRequest::default(); // models::PlaceOrderRequest
    let x_algo_name = Some("x_algo_name_example"); // Option<&str> (optional)

    // Place order
    match order_api::place_order(&configuration, place_order_request, x_algo_name).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling order_api::place_order: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**place_order_request** | [**PlaceOrderRequest**](PlaceOrderRequest.md) |  | [required] |
**x_algo_name** | Option<**String**> | Algorithm name, used to track and manage orders |  |

### Return type

[**models::PlaceOrderResponse**](PlaceOrderResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

