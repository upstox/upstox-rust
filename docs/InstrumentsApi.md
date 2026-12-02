# upstox_client::apis::instruments_api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**search_instrument**](InstrumentsApi.md#search_instrument) | **GET** /v2/instruments/search | Search instruments



## search_instrument

> models::SearchInstrumentResponse search_instrument(query, exchanges, segments, instrument_types, expiry, atm_offset, page_number, records)

Search instruments

This API provides the functionality to retrieve the instrument details for searched query

### Example

```rust
use upstox_client::apis::instruments_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let query = "query_example"; // &str
    let exchanges = Some("exchanges_example"); // Option<&str> (optional)
    let segments = Some("segments_example"); // Option<&str> (optional)
    let instrument_types = Some("instrument_types_example"); // Option<&str> (optional)
    let expiry = Some("expiry_example"); // Option<&str> (optional)
    let atm_offset = Some(56); // Option<i32> (optional)
    let page_number = Some(56); // Option<i32> (optional)
    let records = Some(56); // Option<i32> (optional)

    // Search instruments
    match instruments_api::search_instrument(&configuration, query, exchanges, segments, instrument_types, expiry, atm_offset, page_number, records).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling instruments_api::search_instrument: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**query** | **String** | natural language query | [required] |
**exchanges** | Option<**String**> | Comma separated exchanges |  |
**segments** | Option<**String**> | Comma separated segments |  |
**instrument_types** | Option<**String**> | Comma separated instrument types |  |
**expiry** | Option<**String**> | expiry in format: yyyy-MM-dd |  |
**atm_offset** | Option<**i32**> | page number greater than or equal to 1 |  |
**page_number** | Option<**i32**> | ATM offset number for queries like ATM, ATM+1, ATM-1, etc. |  |[default to 1]
**records** | Option<**i32**> | no of records in a single page |  |[default to 10]

### Return type

[**models::SearchInstrumentResponse**](SearchInstrumentResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

