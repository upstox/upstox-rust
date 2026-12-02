# upstox_client::apis::portfolio_api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**convert_positions**](PortfolioApi.md#convert_positions) | **PUT** /v2/portfolio/convert-position | Convert Positions
[**get_holdings**](PortfolioApi.md#get_holdings) | **GET** /v2/portfolio/long-term-holdings | Get Holdings
[**get_mtf_positions**](PortfolioApi.md#get_mtf_positions) | **GET** /v3/portfolio/mtf-positions | Get MTF positions
[**get_positions**](PortfolioApi.md#get_positions) | **GET** /v2/portfolio/short-term-positions | Get Positions



## convert_positions

> models::ConvertPositionResponse convert_positions(convert_position_request)

Convert Positions

Convert the margin product of an open position

### Example

```rust
use upstox_client::apis::portfolio_api;
use upstox_client::upstox;
use upstox_client::models;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let convert_position_request = models::ConvertPositionRequest::default(); // models::ConvertPositionRequest

    // Convert Positions
    match portfolio_api::convert_positions(&configuration, convert_position_request).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling portfolio_api::convert_positions: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**convert_position_request** | [**ConvertPositionRequest**](ConvertPositionRequest.md) |  | [required] |

### Return type

[**models::ConvertPositionResponse**](ConvertPositionResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_holdings

> models::GetHoldingsResponse get_holdings()

Get Holdings

Fetches the holdings which the user has bought/sold in previous trading sessions.

### Example

```rust
use upstox_client::apis::portfolio_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // Get Holdings
    match portfolio_api::get_holdings(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling portfolio_api::get_holdings: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetHoldingsResponse**](GetHoldingsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_mtf_positions

> models::GetPositionResponse get_mtf_positions()

Get MTF positions

This API allows you to get MTF positions.

### Example

```rust
use upstox_client::apis::portfolio_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // Get MTF positions
    match portfolio_api::get_mtf_positions(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling portfolio_api::get_mtf_positions: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetPositionResponse**](GetPositionResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_positions

> models::GetPositionResponse get_positions()

Get Positions

Fetches the current positions for the user for the current day.

### Example

```rust
use upstox_client::apis::portfolio_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // Get Positions
    match portfolio_api::get_positions(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling portfolio_api::get_positions: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetPositionResponse**](GetPositionResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

