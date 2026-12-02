# upstox_client::apis::charge_api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_brokerage**](ChargeApi.md#get_brokerage) | **GET** /v2/charges/brokerage | Brokerage details
[**post_margin**](ChargeApi.md#post_margin) | **POST** /v2/charges/margin | Calculate Margin



## get_brokerage

> models::GetBrokerageResponse get_brokerage(instrument_token, quantity, product, transaction_type, price)

Brokerage details

Compute Brokerage Charges

### Example

```rust
use upstox_client::apis::charge_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let instrument_token = "instrument_token_example"; // &str
    let quantity = 56; // i32
    let product = "product_example"; // &str
    let transaction_type = "transaction_type_example"; // &str
    let price = 3.4; // f64

    // Brokerage details
    match charge_api::get_brokerage(&configuration, instrument_token, quantity, product, transaction_type, price).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling charge_api::get_brokerage: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_token** | **String** | Key of the instrument | [required] |
**quantity** | **i32** | Quantity with which the order is to be placed | [required] |
**product** | **String** | Product with which the order is to be placed | [required] |
**transaction_type** | **String** | Indicates whether its a BUY or SELL order | [required] |
**price** | **f64** | Price with which the order is to be placed | [required] |

### Return type

[**models::GetBrokerageResponse**](GetBrokerageResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## post_margin

> models::PostMarginResponse post_margin(margin_request)

Calculate Margin

Compute Margin

### Example

```rust
use upstox_client::apis::charge_api;
use upstox_client::upstox;
use upstox_client::models;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let margin_request = models::MarginRequest::default(); // models::MarginRequest

    // Calculate Margin
    match charge_api::post_margin(&configuration, margin_request).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling charge_api::post_margin: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**margin_request** | [**MarginRequest**](MarginRequest.md) |  | [required] |

### Return type

[**models::PostMarginResponse**](PostMarginResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

