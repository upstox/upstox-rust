# upstox_client::apis::mutual_fund_api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_mutual_fund_holdings**](MutualFundApi.md#get_mutual_fund_holdings) | **GET** /v2/mf/holdings | Get mutual fund holdings
[**get_mutual_fund_order**](MutualFundApi.md#get_mutual_fund_order) | **GET** /v2/mf/orders/{order_id} | Get mutual fund order by id
[**get_mutual_fund_orders**](MutualFundApi.md#get_mutual_fund_orders) | **GET** /v2/mf/orders | Get mutual fund orders
[**get_mutual_fund_sips**](MutualFundApi.md#get_mutual_fund_sips) | **GET** /v2/mf/sips | Get mutual fund SIPs



## get_mutual_fund_holdings

> models::GetMutualFundHoldingsResponse get_mutual_fund_holdings()

Get mutual fund holdings

Returns mutual fund holdings for the authenticated user.

### Example

```rust
use upstox_client::apis::mutual_fund_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // Get mutual fund holdings
    match mutual_fund_api::get_mutual_fund_holdings(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling mutual_fund_api::get_mutual_fund_holdings: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetMutualFundHoldingsResponse**](GetMutualFundHoldingsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_mutual_fund_order

> models::GetMutualFundOrderDetailsResponse get_mutual_fund_order(order_id)

Get mutual fund order by id

Returns a single mutual fund order by order id.

### Example

```rust
use upstox_client::apis::mutual_fund_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let order_id = "order_id_example"; // &str

    // Get mutual fund order by id
    match mutual_fund_api::get_mutual_fund_order(&configuration, order_id).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling mutual_fund_api::get_mutual_fund_order: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**order_id** | **String** | Mutual fund order id | [required] |

### Return type

[**models::GetMutualFundOrderDetailsResponse**](GetMutualFundOrderDetailsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_mutual_fund_orders

> models::GetMutualFundOrdersResponse get_mutual_fund_orders(status, transaction_type, page_number, records)

Get mutual fund orders

Returns mutual fund orders from the last 7 days for the authenticated user.

### Example

```rust
use upstox_client::apis::mutual_fund_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let status = Some("status_example"); // Option<&str> (optional)
    let transaction_type = Some("transaction_type_example"); // Option<&str> (optional)
    let page_number = Some(56); // Option<i32> (optional)
    let records = Some(56); // Option<i32> (optional)

    // Get mutual fund orders
    match mutual_fund_api::get_mutual_fund_orders(&configuration, status, transaction_type, page_number, records).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling mutual_fund_api::get_mutual_fund_orders: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**status** | Option<**String**> | Mutual fund order status |  |[default to ALL]
**transaction_type** | Option<**String**> | Mutual fund order transaction type |  |[default to ALL]
**page_number** | Option<**i32**> | Page number for pagination. |  |[default to 1]
**records** | Option<**i32**> | no of records in a single page |  |[default to 10]

### Return type

[**models::GetMutualFundOrdersResponse**](GetMutualFundOrdersResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_mutual_fund_sips

> models::GetMutualFundSipsResponse get_mutual_fund_sips(page_number, records)

Get mutual fund SIPs

Returns active and paused SIP orders for the authenticated user.

### Example

```rust
use upstox_client::apis::mutual_fund_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let page_number = Some(56); // Option<i32> (optional)
    let records = Some(56); // Option<i32> (optional)

    // Get mutual fund SIPs
    match mutual_fund_api::get_mutual_fund_sips(&configuration, page_number, records).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling mutual_fund_api::get_mutual_fund_sips: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page_number** | Option<**i32**> | Page number for pagination. |  |[default to 1]
**records** | Option<**i32**> | no of records in a single page |  |[default to 10]

### Return type

[**models::GetMutualFundSipsResponse**](GetMutualFundSipsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

