# \LoginApi

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**authorize**](LoginApi.md#authorize) | **GET** /v2/login/authorization/dialog | Authorize API
[**generate_token_via_totp_and_pin**](LoginApi.md#generate_token_via_totp_and_pin) | **POST** /v2/totp-login/authorization/token | Generate token using TOTP and PIN
[**init_token_request_for_indie_user**](LoginApi.md#init_token_request_for_indie_user) | **POST** /v3/login/auth/token/request/{client_id} | Init token API
[**logout**](LoginApi.md#logout) | **DELETE** /v2/logout | Logout
[**token**](LoginApi.md#token) | **POST** /v2/login/authorization/token | Get token API



## authorize

> authorize(client_id, redirect_uri, state, scope)
Authorize API

This provides details on the login endpoint.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**client_id** | **String** |  | [required] |
**redirect_uri** | **String** |  | [required] |
**state** | Option<**String**> |  |  |
**scope** | Option<**String**> |  |  |

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## generate_token_via_totp_and_pin

> models::TokenResponse generate_token_via_totp_and_pin(x_api_key, totp_pin_token_request, x_user_id)
Generate token using TOTP and PIN

This API generates an access token for an automation client using the app's API key together with the user's 6-digit PIN and 6-digit TOTP

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**x_api_key** | **String** | OAuth API key that identifies the app | [required] |
**totp_pin_token_request** | [**TotpPinTokenRequest**](TotpPinTokenRequest.md) |  | [required] |
**x_user_id** | Option<**String**> | User id to log in. Required for multi-client apps (6 alphanumeric characters); optional for individual apps, but must match the app's registered user when supplied |  |

### Return type

[**models::TokenResponse**](TokenResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## init_token_request_for_indie_user

> models::IndieUserInitTokenResponse init_token_request_for_indie_user(client_id, indie_user_token_request)
Init token API

This API provides the initialize the generate token and it's expiry for an indie user

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**client_id** | **String** |  | [required] |
**indie_user_token_request** | [**IndieUserTokenRequest**](IndieUserTokenRequest.md) |  | [required] |

### Return type

[**models::IndieUserInitTokenResponse**](IndieUserInitTokenResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## logout

> models::LogoutResponse logout()
Logout

Logout

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::LogoutResponse**](LogoutResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## token

> models::TokenResponse token(code, client_id, client_secret, redirect_uri, grant_type, refresh_extended_token)
Get token API

This API provides the functionality to obtain opaque token from authorization_code exchange and also provides the user’s profile in the same response.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**code** | **String** |  | [required] |
**client_id** | **String** | OAuth API key that is a public identifier for app | [required] |
**client_secret** | **String** | OAuth client secret that is a private secret known only to app and authorization server | [required] |
**redirect_uri** | **String** | Authorization server will redirect the user back to the application via redirect url | [required] |
**grant_type** | **String** | Type of grant used to get an access token | [required] |
**refresh_extended_token** | Option<**bool**> | Whether to refresh (regenerate) the extended access token. Defaults to false when absent. Set to true to refresh; false or omit to reuse an existing extended token when available. |  |

### Return type

[**models::TokenResponse**](TokenResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/x-www-form-urlencoded
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]

