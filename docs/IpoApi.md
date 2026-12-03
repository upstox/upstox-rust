# upstox_client::apis::ipo_api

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

### Example

```rust
use upstox_client::apis::ipo_api;
use upstox_client::upstox;
use upstox_client::models;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let ipo_apply_request = models::IpoApplyRequest::default(); // models::IpoApplyRequest

    // Apply for IPO
    match ipo_api::apply_for_ipo(&configuration, ipo_apply_request).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling ipo_api::apply_for_ipo: {e}"),
    }
}
```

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

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## cancel_ipo_order

> models::IpoCancelResponse cancel_ipo_order(order_id)

Cancel IPO Order

Cancels/deletes an IPO order of the authenticated user by order id.

### Example

```rust
use upstox_client::apis::ipo_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let order_id = "order_id_example"; // &str

    // Cancel IPO Order
    match ipo_api::cancel_ipo_order(&configuration, order_id).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling ipo_api::cancel_ipo_order: {e}"),
    }
}
```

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

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_ipo_details

> models::IpoDetailsResponse get_ipo_details(id)

Get IPO Details

Fetches detailed information for an IPO by its slug ID.

### Example

```rust
use upstox_client::apis::ipo_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let id = "id_example"; // &str

    // Get IPO Details
    match ipo_api::get_ipo_details(&configuration, id).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling ipo_api::get_ipo_details: {e}"),
    }
}
```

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

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_ipo_listing

> models::IpoListingResponse get_ipo_listing(status, issue_type, page_number, records)

Get IPO Listing

Fetches list of IPOs filtered by status.

### Example

```rust
use upstox_client::apis::ipo_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let status = Some("status_example"); // Option<&str> (optional)
    let issue_type = Some("issue_type_example"); // Option<&str> (optional)
    let page_number = Some("page_number_example"); // Option<&str> (optional)
    let records = Some("records_example"); // Option<&str> (optional)

    // Get IPO Listing
    match ipo_api::get_ipo_listing(&configuration, status, issue_type, page_number, records).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling ipo_api::get_ipo_listing: {e}"),
    }
}
```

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

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_ipo_order_by_id

> models::IpoOrderDetailResponse get_ipo_order_by_id(order_id)

Get IPO Order

Fetches a single IPO order of the authenticated user by order id.

### Example

```rust
use upstox_client::apis::ipo_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let order_id = "order_id_example"; // &str

    // Get IPO Order
    match ipo_api::get_ipo_order_by_id(&configuration, order_id).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling ipo_api::get_ipo_order_by_id: {e}"),
    }
}
```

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

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_ipo_orders

> models::IpoOrderResponse get_ipo_orders(page_number, records)

Get IPO Orders

Fetches the authenticated user's IPO orders/applications.

### Example

```rust
use upstox_client::apis::ipo_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let page_number = Some("page_number_example"); // Option<&str> (optional)
    let records = Some("records_example"); // Option<&str> (optional)

    // Get IPO Orders
    match ipo_api::get_ipo_orders(&configuration, page_number, records).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling ipo_api::get_ipo_orders: {e}"),
    }
}
```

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

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

