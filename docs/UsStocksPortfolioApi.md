# upstox_client::apis::us_stocks_portfolio_api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_us_holdings**](UsStocksPortfolioApi.md#get_us_holdings) | **GET** /v2/us/portfolio/holdings | Get US stocks holdings



## get_us_holdings

> models::UsHoldingsResponse get_us_holdings()

Get US stocks holdings

Returns the user's US stocks holdings.

### Example

```rust
use upstox_client::apis::us_stocks_portfolio_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // Get US stocks holdings
    match us_stocks_portfolio_api::get_us_holdings(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling us_stocks_portfolio_api::get_us_holdings: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::UsHoldingsResponse**](UsHoldingsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

