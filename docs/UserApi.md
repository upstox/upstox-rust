# \UserApi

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_kill_switch

> models::KillSwitchResponse get_kill_switch()
Get kill switch status

Returns the disable/enable status of all trading segments for the user.

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::KillSwitchResponse**](KillSwitchResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_payin_history

> models::PaymentHistoryResponse get_payin_history()


### Parameters

This endpoint does not need any parameter.

### Return type

[**models::PaymentHistoryResponse**](PaymentHistoryResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_payout_history

> models::PaymentHistoryResponse get_payout_history()


### Parameters

This endpoint does not need any parameter.

### Return type

[**models::PaymentHistoryResponse**](PaymentHistoryResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_payout_modes

> models::PayoutModesResponse get_payout_modes()


### Parameters

This endpoint does not need any parameter.

### Return type

[**models::PayoutModesResponse**](PayoutModesResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_profile

> models::GetProfileResponse get_profile()
Get profile

This API allows to fetch the complete information of the user who is logged in including the products, order types and exchanges enabled for the user

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetProfileResponse**](GetProfileResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_user_fund_margin

> models::GetUserFundMarginResponse get_user_fund_margin(segment)
Get User Fund And Margin

Shows the balance of the user in equity and commodity market.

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_user_fund_margin_v3

> models::GetUserFundMarginV3Response get_user_fund_margin_v3()
Get User Fund And Margin

Shows the detailed balance breakdown of the user including cash, pledged margin, available-to-trade, and unavailable-to-trade components.

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetUserFundMarginV3Response**](GetUserFundMarginV3Response.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_user_ips

> models::UserIpResponse get_user_ips()


### Parameters

This endpoint does not need any parameter.

### Return type

[**models::UserIpResponse**](UserIpResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## initiate_payout

> models::PayoutDetailsResponse initiate_payout(initiate_payout_request)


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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## modify_payout

> models::PayoutDetailsResponse modify_payout(transaction_id, modify_payout_request)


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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## update_kill_switch

> models::KillSwitchResponse update_kill_switch(kill_switch_segment_update_request)
Update kill switch

Enable or disable specific trading segments.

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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## update_user_ip

> models::UserIpResponse update_user_ip(update_user_ip_request)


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

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]

