# \OrderApi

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## cancel_order

> models::CancelOrderResponse cancel_order(order_id, x_algo_name)
Cancel order

Cancel order API can be used for two purposes: Cancelling an open order which could be an AMO or a normal order It is also used to EXIT a CO or OCO(bracket order)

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## exit_positions

> models::CancelOrExitMultiOrderResponse exit_positions(tag, segment, x_algo_name)
Exit all positions

This API provides the functionality to exit all the positions 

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_order_book

> models::GetOrderBookResponse get_order_book()
Get order book

This API provides the list of orders placed by the user. The orders placed by the user is transient for a day and is cleared by the end of the trading session. This API returns all states of the orders, namely, open, pending, and filled ones.

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetOrderBookResponse**](GetOrderBookResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_order_details

> models::GetOrderResponse get_order_details(order_id, tag)
Get order history

This API provides the details of the particular order the user has placed. The orders placed by the user is transient for a day and are cleared by the end of the trading session. This API returns all states of the orders, namely, open, pending, and filled ones.  The order history can be requested either using order_id or tag.  If both the options are passed, the history of the order which precisely matches both the order_id and tag will be returned in the response.  If only the tag is passed, the history of all the associated orders which matches the tag will be shared in the response.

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_order_status

> models::GetOrderDetailsResponse get_order_status(order_id)
Get order details

This API provides the recent detail of the particular order the user has placed. The orders placed by the user is transient for a day and are cleared by the end of the trading session.\\n\\nThe order details can be requested using order_id.  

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_trade_history

> models::GetTradeResponse get_trade_history()
Get trades

Retrieve the trades executed for the day

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetTradeResponse**](GetTradeResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_trades_by_order

> models::GetTradeResponse get_trades_by_order(order_id)
Get trades for order

Retrieve the trades executed for an order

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## modify_order

> models::ModifyOrderResponse modify_order(modify_order_request, x_algo_name)
Modify order

This API allows you to modify an order. For modification orderId is mandatory. With orderId you need to send the optional parameter which needs to be modified. In case the optional parameters aren't sent, the default will be considered from the original order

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## place_multi_order

> models::MultiOrderResponse place_multi_order(multi_order_request, origin, x_algo_name)
Place multi order

This API allows you to place multiple orders to the exchange via Upstox.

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## place_order

> models::PlaceOrderResponse place_order(place_order_request, x_algo_name)
Place order

This API allows you to place an order to the exchange via Upstox.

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]

