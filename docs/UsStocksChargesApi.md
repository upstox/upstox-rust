# upstox_client::apis::us_stocks_charges_api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**calculate_us_margin**](UsStocksChargesApi.md#calculate_us_margin) | **POST** /v2/us/charges/margin | Calculate US stocks margin



## calculate_us_margin

> models::UsMarginResponse calculate_us_margin(us_margin_request)

Calculate US stocks margin

Returns the margin up to 20 orders require (trade value + brokerage + GST for a buy), the buying power available, any shortfall, and whether it is sufficient. Takes order estimate bodies; nothing is placed. A market order is valued at the last traded price. No leverage is offered on US stocks.

### Example

```rust
use upstox_client::apis::us_stocks_charges_api;
use upstox_client::upstox;
use upstox_client::models;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let us_margin_request = models::UsMarginRequest::default(); // models::UsMarginRequest

    // Calculate US stocks margin
    match us_stocks_charges_api::calculate_us_margin(&configuration, us_margin_request).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling us_stocks_charges_api::calculate_us_margin: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**us_margin_request** | [**UsMarginRequest**](UsMarginRequest.md) |  | [required] |

### Return type

[**models::UsMarginResponse**](UsMarginResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

