# \FundamentalsApi

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_balance_sheet**](FundamentalsApi.md#get_balance_sheet) | **GET** /v2/fundamentals/{isin}/balance-sheet | Get Balance Sheet
[**get_cash_flow**](FundamentalsApi.md#get_cash_flow) | **GET** /v2/fundamentals/{isin}/cash-flow | Get Cash Flow
[**get_company_profile**](FundamentalsApi.md#get_company_profile) | **GET** /v2/fundamentals/{isin}/profile | Get Company Profile
[**get_competitors**](FundamentalsApi.md#get_competitors) | **GET** /v2/fundamentals/{instrument_key}/competitors | Get Competitors
[**get_corporate_actions**](FundamentalsApi.md#get_corporate_actions) | **GET** /v2/fundamentals/{isin}/corporate-actions | Get Corporate Actions
[**get_income_statement**](FundamentalsApi.md#get_income_statement) | **GET** /v2/fundamentals/{isin}/income-statement | Get Income Statement
[**get_key_ratios**](FundamentalsApi.md#get_key_ratios) | **GET** /v2/fundamentals/{isin}/key-ratios | Get Key Ratios
[**get_share_holdings**](FundamentalsApi.md#get_share_holdings) | **GET** /v2/fundamentals/{isin}/share-holdings | Get Share Holdings



## get_balance_sheet

> models::BalanceSheetResponse get_balance_sheet(isin, r#type, fs)
Get Balance Sheet

Fetches balance sheet data for the given ISIN.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**isin** | **String** | ISIN of the company | [required] |
**r#type** | Option<**String**> | Report type. Allowed values: consolidated or standalone |  |[default to consolidated]
**fs** | Option<**bool**> | Whether to include the full financial statement |  |[default to false]

### Return type

[**models::BalanceSheetResponse**](BalanceSheetResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_cash_flow

> models::CashFlowResponse get_cash_flow(isin, r#type, fs)
Get Cash Flow

Fetches cash flow data for the given ISIN.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**isin** | **String** | ISIN of the company | [required] |
**r#type** | Option<**String**> | Report type. Allowed values: consolidated, standalone |  |[default to consolidated]
**fs** | Option<**bool**> | Whether to include the full financial statement |  |[default to false]

### Return type

[**models::CashFlowResponse**](CashFlowResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_company_profile

> models::CompanyProfileResponse get_company_profile(isin)
Get Company Profile

Fetches company profile information for the given ISIN.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**isin** | **String** | ISIN of the company | [required] |

### Return type

[**models::CompanyProfileResponse**](CompanyProfileResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_competitors

> models::CompetitorsResponse get_competitors(instrument_key)
Get Competitors

Fetches the list of competitors for the given instrument_key.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**instrument_key** | **String** | Instrument key of the company | [required] |

### Return type

[**models::CompetitorsResponse**](CompetitorsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_corporate_actions

> models::CorporateActionsResponse get_corporate_actions(isin)
Get Corporate Actions

Fetches corporate actions for the given ISIN.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**isin** | **String** | ISIN of the company | [required] |

### Return type

[**models::CorporateActionsResponse**](CorporateActionsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_income_statement

> models::IncomeStatementResponse get_income_statement(isin, r#type, time_period, fs)
Get Income Statement

Fetches income statement data for the given ISIN.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**isin** | **String** | ISIN of the company | [required] |
**r#type** | Option<**String**> | Report type. Allowed values: consolidated or standalone |  |[default to consolidated]
**time_period** | Option<**String**> | Time period. Allowed values: yearly, quarterly |  |[default to yearly]
**fs** | Option<**bool**> | Whether to include the full financial statement |  |[default to false]

### Return type

[**models::IncomeStatementResponse**](IncomeStatementResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_key_ratios

> models::KeyRatiosResponse get_key_ratios(isin)
Get Key Ratios

Fetches key financial ratios for the given ISIN.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**isin** | **String** | ISIN of the company | [required] |

### Return type

[**models::KeyRatiosResponse**](KeyRatiosResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]


## get_share_holdings

> models::ShareHoldingsResponse get_share_holdings(isin)
Get Share Holdings

Fetches shareholding pattern for the given ISIN.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**isin** | **String** | ISIN of the company | [required] |

### Return type

[**models::ShareHoldingsResponse**](ShareHoldingsResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [Back to API list] [Back to Model list] [Back to README]

