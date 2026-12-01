# \OrderV3Api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**cancel_gtt_order**](OrderV3Api.md#cancel_gtt_order) | **DELETE** /v3/order/gtt/cancel | Cancel GTT order
[**cancel_order**](OrderV3Api.md#cancel_order) | **DELETE** /v3/order/cancel | 
[**get_gtt_order_details**](OrderV3Api.md#get_gtt_order_details) | **GET** /v3/order/gtt | Get GTT order details
[**modify_gtt_order**](OrderV3Api.md#modify_gtt_order) | **PUT** /v3/order/gtt/modify | Modify GTT order
[**modify_order**](OrderV3Api.md#modify_order) | **PUT** /v3/order/modify | 
[**place_gtt_order**](OrderV3Api.md#place_gtt_order) | **POST** /v3/order/gtt/place | Place GTT order
[**place_order**](OrderV3Api.md#place_order) | **POST** /v3/order/place | 



## cancel_gtt_order

> models::GttTriggerOrderResponse cancel_gtt_order(gtt_cancel_order_request, origin, x_algo_name)
Cancel GTT order

This API allows you to cancel GTT orders.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**gtt_cancel_order_request** | [**GttCancelOrderRequest**](GttCancelOrderRequest.md) |  | [required] |
**origin** | Option<**String**> |  |  |
**x_algo_name** | Option<**String**> | Algorithm name, used to track and manage orders |  |

### Return type

[**models::GttTriggerOrderResponse**](GttTriggerOrderResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## cancel_order

> models::CancelOrderV3Response cancel_order(order_id, x_algo_name)


### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**order_id** | **String** |  | [required] |
**x_algo_name** | Option<**String**> | Algorithm name, used to track and manage orders |  |

### Return type

[**models::CancelOrderV3Response**](CancelOrderV3Response.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_gtt_order_details

> models::GetGttOrderResponse get_gtt_order_details(gtt_order_id)
Get GTT order details

GTT_ORDER_DESCRIPTION

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**gtt_order_id** | Option<**String**> | Unique identifier of the GTT order for which the order history is required |  |

### Return type

[**models::GetGttOrderResponse**](GetGttOrderResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## modify_gtt_order

> models::GttTriggerOrderResponse modify_gtt_order(gtt_modify_order_request, origin, x_algo_name)
Modify GTT order

This API allows you to modify GTT orders.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**gtt_modify_order_request** | [**GttModifyOrderRequest**](GttModifyOrderRequest.md) |  | [required] |
**origin** | Option<**String**> |  |  |
**x_algo_name** | Option<**String**> | Algorithm name, used to track and manage orders |  |

### Return type

[**models::GttTriggerOrderResponse**](GttTriggerOrderResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## modify_order

> models::ModifyOrderV3Response modify_order(modify_order_request, x_algo_name)


### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**modify_order_request** | [**ModifyOrderRequest**](ModifyOrderRequest.md) |  | [required] |
**x_algo_name** | Option<**String**> | Algorithm name, used to track and manage orders |  |

### Return type

[**models::ModifyOrderV3Response**](ModifyOrderV3Response.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## place_gtt_order

> models::GttTriggerOrderResponse place_gtt_order(gtt_place_order_request, origin, x_algo_name)
Place GTT order

This API allows you to place GTT orders.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**gtt_place_order_request** | [**GttPlaceOrderRequest**](GttPlaceOrderRequest.md) |  | [required] |
**origin** | Option<**String**> |  |  |
**x_algo_name** | Option<**String**> | Algorithm name, used to track and manage orders |  |

### Return type

[**models::GttTriggerOrderResponse**](GttTriggerOrderResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## place_order

> models::PlaceOrderV3Response place_order(place_order_v3_request, x_algo_name)


### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**place_order_v3_request** | [**PlaceOrderV3Request**](PlaceOrderV3Request.md) |  | [required] |
**x_algo_name** | Option<**String**> | Algorithm name, used to track and manage orders |  |

### Return type

[**models::PlaceOrderV3Response**](PlaceOrderV3Response.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]

