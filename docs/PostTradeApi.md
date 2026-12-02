# upstox_client::apis::post_trade_api

All URIs are relative to *https://api.upstox.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_trades_by_date_range**](PostTradeApi.md#get_trades_by_date_range) | **GET** /v2/charges/historical-trades | Get historical trades



## get_trades_by_date_range

> models::TradeHistoryResponse get_trades_by_date_range(start_date, end_date, page_number, page_size, segment)

Get historical trades

This API retrieves the trade history for a specified time interval.

### Example

```rust
use upstox_client::apis::post_trade_api;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    // Configure OAuth2 access token for authorization: OAUTH2
    let configuration = upstox::client("YOUR_ACCESS_TOKEN");
    let start_date = "start_date_example"; // &str
    let end_date = "end_date_example"; // &str
    let page_number = 56; // i32
    let page_size = 56; // i32
    let segment = Some("segment_example"); // Option<&str> (optional)

    // Get historical trades
    match post_trade_api::get_trades_by_date_range(&configuration, start_date, end_date, page_number, page_size, segment).await {
        Ok(response) => println!("{response:?}"),
        Err(e) => eprintln!("Exception when calling post_trade_api::get_trades_by_date_range: {e}"),
    }
}
```

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**start_date** | **String** | Date from which trade history needs to be fetched. Date in YYYY-mm-dd format | [required] |
**end_date** | **String** | Date till which history needs needs to be fetched. Date in YYYY-mm-dd format | [required] |
**page_number** | **i32** | Page number for which you want to fetch trade history  | [required] |
**page_size** | **i32** | How many records you want for a page  | [required] |
**segment** | Option<**String**> | Segment for which data is requested can be from the following options EQ - Equity,   FO - Futures and Options,   COM  - Commodity,   CD - Currency Derivatives MF - Mutual Funds |  |[default to ]

### Return type

[**models::TradeHistoryResponse**](TradeHistoryResponse.md)

### Authorization

OAUTH2

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to README]](../README.md)

