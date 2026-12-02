# upstox_client::apis::options_api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_option_contracts**](OptionsApi.md#get_option_contracts) | **GET** /v2/option/contract | Get option contracts
[**get_put_call_option_chain**](OptionsApi.md#get_put_call_option_chain) | **GET** /v2/option/chain | Get option chain



## get_option_contracts

> models::GetOptionContractResponse get_option_contracts(instrument_key, expiry_date)

Get option contracts

This API provides the functionality to retrieve the option contracts

### Example

```rust
use upstox_client::apis::options_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let instrument_key = "instrument_key_example"; // &str
    let expiry_date = Some("expiry_date_example"); // Option<&str> (optional)

    // Get option contracts
    match options_api::get_option_contracts(&configuration, instrument_key, expiry_date).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling options_api::get_option_contracts: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_key** | **String** | Instrument key for an underlying symbol | [required] |
**expiry_date** | Option<**String**> | Expiry date in format: YYYY-mm-dd |  |

### Return type

[**models::GetOptionContractResponse**](GetOptionContractResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_put_call_option_chain

> models::GetOptionChainResponse get_put_call_option_chain(instrument_key, expiry_date)

Get option chain

This API provides the functionality to retrieve the option chain

### Example

```rust
use upstox_client::apis::options_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let instrument_key = "instrument_key_example"; // &str
    let expiry_date = "expiry_date_example"; // &str

    // Get option chain
    match options_api::get_put_call_option_chain(&configuration, instrument_key, expiry_date).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling options_api::get_put_call_option_chain: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_key** | **String** | Instrument key for an underlying symbol | [required] |
**expiry_date** | **String** | Expiry date in format: YYYY-mm-dd | [required] |

### Return type

[**models::GetOptionChainResponse**](GetOptionChainResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

