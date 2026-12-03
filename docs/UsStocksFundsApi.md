# upstox_client::apis::us_stocks_funds_api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_us_funds**](UsStocksFundsApi.md#get_us_funds) | **GET** /v2/us/funds | Get US stocks funds



## get_us_funds

> models::UsFundsResponse get_us_funds()

Get US stocks funds

Returns the user's US stocks wallet balance in USD.

### Example

```rust
use upstox_client::apis::us_stocks_funds_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // Get US stocks funds
    match us_stocks_funds_api::get_us_funds(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling us_stocks_funds_api::get_us_funds: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::UsFundsResponse**](UsFundsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

