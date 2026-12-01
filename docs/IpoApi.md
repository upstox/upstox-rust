# \IpoApi

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**apply_for_ipo**](IpoApi.md#apply_for_ipo) | **POST** /v2/ipos/orders | Apply for IPO
[**cancel_ipo_order**](IpoApi.md#cancel_ipo_order) | **DELETE** /v2/ipos/orders/{order_id} | Cancel IPO Order
[**get_ipo_details**](IpoApi.md#get_ipo_details) | **GET** /v2/ipos/{id} | Get IPO Details
[**get_ipo_listing**](IpoApi.md#get_ipo_listing) | **GET** /v2/ipos | Get IPO Listing
[**get_ipo_order_by_id**](IpoApi.md#get_ipo_order_by_id) | **GET** /v2/ipos/orders/{order_id} | Get IPO Order
[**get_ipo_orders**](IpoApi.md#get_ipo_orders) | **GET** /v2/ipos/orders | Get IPO Orders



## apply_for_ipo

> models::IpoApplyResponse apply_for_ipo(ipo_apply_request)
Apply for IPO

Places an IPO application for the authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ipo_apply_request** | [**IpoApplyRequest**](IpoApplyRequest.md) |  | [required] |

### Return type

[**models::IpoApplyResponse**](IpoApplyResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## cancel_ipo_order

> models::IpoCancelResponse cancel_ipo_order(order_id)
Cancel IPO Order

Cancels/deletes an IPO order of the authenticated user by order id.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**order_id** | **String** | IPO application id, as returned in `order_id` by the apply and orders APIs | [required] |

### Return type

[**models::IpoCancelResponse**](IpoCancelResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_ipo_details

> models::IpoDetailsResponse get_ipo_details(id)
Get IPO Details

Fetches detailed information for an IPO by its slug ID.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **String** | IPO id (slug), as returned in `id` by the IPO listing API | [required] |

### Return type

[**models::IpoDetailsResponse**](IpoDetailsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_ipo_listing

> models::IpoListingResponse get_ipo_listing(status, issue_type, page_number, records)
Get IPO Listing

Fetches list of IPOs filtered by status.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**status** | Option<**String**> | IPO status to filter by |  |
**issue_type** | Option<**String**> | Issue type filter. `regular` is a mainboard issue. Returns both when omitted |  |
**page_number** | Option<**String**> | Page number, starting at 1 |  |
**records** | Option<**String**> | Number of records per page |  |

### Return type

[**models::IpoListingResponse**](IpoListingResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_ipo_order_by_id

> models::IpoOrderDetailResponse get_ipo_order_by_id(order_id)
Get IPO Order

Fetches a single IPO order of the authenticated user by order id.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**order_id** | **String** | IPO application id, as returned in `order_id` by the apply and orders APIs | [required] |

### Return type

[**models::IpoOrderDetailResponse**](IpoOrderDetailResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_ipo_orders

> models::IpoOrderResponse get_ipo_orders(page_number, records)
Get IPO Orders

Fetches the authenticated user's IPO orders/applications.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_number** | Option<**String**> | Page number, starting at 1 |  |
**records** | Option<**String**> | Number of records per page |  |

### Return type

[**models::IpoOrderResponse**](IpoOrderResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]

