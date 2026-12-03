# upstox_client::apis::user_api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**cancel_payout**](UserApi.md#cancel_payout) | **DELETE** /v2/user/payments/payout/{transaction_id} | 
[**get_kill_switch**](UserApi.md#get_kill_switch) | **GET** /v2/user/kill-switch | Get kill switch status
[**get_payin_history**](UserApi.md#get_payin_history) | **GET** /v2/user/payments/payin | 
[**get_payout_history**](UserApi.md#get_payout_history) | **GET** /v2/user/payments/payout | 
[**get_payout_modes**](UserApi.md#get_payout_modes) | **GET** /v2/user/payments/payout/modes | 
[**get_profile**](UserApi.md#get_profile) | **GET** /v2/user/profile | Get profile
[**get_user_fund_margin**](UserApi.md#get_user_fund_margin) | **GET** /v2/user/get-funds-and-margin | Get User Fund And Margin
[**get_user_fund_margin_v3**](UserApi.md#get_user_fund_margin_v3) | **GET** /v3/user/get-funds-and-margin | Get User Fund And Margin
[**get_user_ips**](UserApi.md#get_user_ips) | **GET** /v2/user/ip | 
[**initiate_payout**](UserApi.md#initiate_payout) | **POST** /v2/user/payments/payout | 
[**modify_payout**](UserApi.md#modify_payout) | **PUT** /v2/user/payments/payout/{transaction_id} | 
[**update_kill_switch**](UserApi.md#update_kill_switch) | **POST** /v2/user/kill-switch | Update kill switch
[**update_user_ip**](UserApi.md#update_user_ip) | **PUT** /v2/user/ip | 



## cancel_payout

> models::PayoutDetailsResponse cancel_payout(transaction_id)


### Example

```rust
use upstox_client::apis::user_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let transaction_id = "transaction_id_example"; // &str

    // ### Parameters
    match user_api::cancel_payout(&configuration, transaction_id).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling user_api::cancel_payout: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**transaction_id** | **String** | Payout transaction id | [required] |

### Return type

[**models::PayoutDetailsResponse**](PayoutDetailsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_kill_switch

> models::KillSwitchResponse get_kill_switch()

Get kill switch status

Returns the disable/enable status of all trading segments for the user.

### Example

```rust
use upstox_client::apis::user_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // Get kill switch status
    match user_api::get_kill_switch(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling user_api::get_kill_switch: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::KillSwitchResponse**](KillSwitchResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_payin_history

> models::PaymentHistoryResponse get_payin_history()


### Example

```rust
use upstox_client::apis::user_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // ### Parameters
    match user_api::get_payin_history(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling user_api::get_payin_history: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::PaymentHistoryResponse**](PaymentHistoryResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_payout_history

> models::PaymentHistoryResponse get_payout_history()


### Example

```rust
use upstox_client::apis::user_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // ### Parameters
    match user_api::get_payout_history(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling user_api::get_payout_history: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::PaymentHistoryResponse**](PaymentHistoryResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_payout_modes

> models::PayoutModesResponse get_payout_modes()


### Example

```rust
use upstox_client::apis::user_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // ### Parameters
    match user_api::get_payout_modes(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling user_api::get_payout_modes: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::PayoutModesResponse**](PayoutModesResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_profile

> models::GetProfileResponse get_profile()

Get profile

This API allows to fetch the complete information of the user who is logged in including the products, order types and exchanges enabled for the user

### Example

```rust
use upstox_client::apis::user_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // Get profile
    match user_api::get_profile(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling user_api::get_profile: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetProfileResponse**](GetProfileResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_user_fund_margin

> models::GetUserFundMarginResponse get_user_fund_margin(segment)

Get User Fund And Margin

Shows the balance of the user in equity and commodity market.

### Example

```rust
use upstox_client::apis::user_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let segment = Some("segment_example"); // Option<&str> (optional)

    // Get User Fund And Margin
    match user_api::get_user_fund_margin(&configuration, segment).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling user_api::get_user_fund_margin: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**segment** | Option<**String**> |  |  |

### Return type

[**models::GetUserFundMarginResponse**](GetUserFundMarginResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_user_fund_margin_v3

> models::GetUserFundMarginV3Response get_user_fund_margin_v3()

Get User Fund And Margin

Shows the detailed balance breakdown of the user including cash, pledged margin, available-to-trade, and unavailable-to-trade components.

### Example

```rust
use upstox_client::apis::user_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // Get User Fund And Margin
    match user_api::get_user_fund_margin_v3(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling user_api::get_user_fund_margin_v3: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetUserFundMarginV3Response**](GetUserFundMarginV3Response.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## get_user_ips

> models::UserIpResponse get_user_ips()


### Example

```rust
use upstox_client::apis::user_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");

    // ### Parameters
    match user_api::get_user_ips(&configuration).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling user_api::get_user_ips: {e}"),
    }
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::UserIpResponse**](UserIpResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## initiate_payout

> models::PayoutDetailsResponse initiate_payout(initiate_payout_request)


### Example

```rust
use upstox_client::apis::user_api;
use upstox_client::upstox;
use upstox_client::models;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let initiate_payout_request = models::InitiatePayoutRequest::default(); // models::InitiatePayoutRequest

    // ### Parameters
    match user_api::initiate_payout(&configuration, initiate_payout_request).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling user_api::initiate_payout: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**initiate_payout_request** | [**InitiatePayoutRequest**](InitiatePayoutRequest.md) |  | [required] |

### Return type

[**models::PayoutDetailsResponse**](PayoutDetailsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## modify_payout

> models::PayoutDetailsResponse modify_payout(transaction_id, modify_payout_request)


### Example

```rust
use upstox_client::apis::user_api;
use upstox_client::upstox;
use upstox_client::models;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let transaction_id = "transaction_id_example"; // &str
    let modify_payout_request = models::ModifyPayoutRequest::default(); // models::ModifyPayoutRequest

    // ### Parameters
    match user_api::modify_payout(&configuration, transaction_id, modify_payout_request).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling user_api::modify_payout: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**transaction_id** | **String** | Payout transaction id | [required] |
**modify_payout_request** | [**ModifyPayoutRequest**](ModifyPayoutRequest.md) |  | [required] |

### Return type

[**models::PayoutDetailsResponse**](PayoutDetailsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## update_kill_switch

> models::KillSwitchResponse update_kill_switch(kill_switch_segment_update_request)

Update kill switch

Enable or disable specific trading segments.

### Example

```rust
use upstox_client::apis::user_api;
use upstox_client::upstox;
use upstox_client::models;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let kill_switch_segment_update_request = vec![models::KillSwitchSegmentUpdateRequest::default()]; // Vec<models::KillSwitchSegmentUpdateRequest>

    // Update kill switch
    match user_api::update_kill_switch(&configuration, kill_switch_segment_update_request).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling user_api::update_kill_switch: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**kill_switch_segment_update_request** | [**Vec<models::KillSwitchSegmentUpdateRequest>**](KillSwitchSegmentUpdateRequest.md) |  | [required] |

### Return type

[**models::KillSwitchResponse**](KillSwitchResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)


## update_user_ip

> models::UserIpResponse update_user_ip(update_user_ip_request)


### Example

```rust
use upstox_client::apis::user_api;
use upstox_client::upstox;
use upstox_client::models;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let update_user_ip_request = models::UpdateUserIpRequest::default(); // models::UpdateUserIpRequest

    // ### Parameters
    match user_api::update_user_ip(&configuration, update_user_ip_request).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling user_api::update_user_ip: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**update_user_ip_request** | [**UpdateUserIpRequest**](UpdateUserIpRequest.md) |  | [required] |

### Return type

[**models::UserIpResponse**](UserIpResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

