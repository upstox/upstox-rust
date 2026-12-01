# \UsStocksOrderApi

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## estimate_us_order

> models::UsOrderEstimateResponse estimate_us_order(us_order_estimate_request)
Estimate US stocks order charges

Returns the brokerage, GST and US fees for an order before it is placed; nothing is placed. A market order is estimated at the price sent.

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_us_order_book

> models::UsOrderBookResponse get_us_order_book(tag)
Get US stocks order book

Returns the user's US stocks orders for the day, in every state; optionally only those with a tag.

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_us_order_details

> models::UsOrderDetailsResponse get_us_order_details(order_id)
Get US stocks order details

Returns the latest state of one US stocks order.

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## place_us_order

> models::UsOrderResponse place_us_order(us_place_order_request)
Place US stocks order

Places a market or limit order for a US stock, sized by quantity or by USD amount.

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]

