# UsOrderBookData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | Option<**String**> |  | [optional][readonly]
**exchange** | Option<**String**> |  | [optional][readonly]
**validity** | Option<**String**> |  | [optional][readonly]
**price** | Option<**f64**> | Limit price in USD | [optional][readonly]
**quantity** | Option<**f64**> | Ordered shares | [optional][readonly]
**amount** | Option<**f64**> | USD amount for an amount order | [optional][readonly]
**status** | Option<**Status**> | Order status, normalised from the US order book; an open order is scheduled while the market is closed (enum: complete, open, queued, cancelled, cancelled_partially, failed, failed_partially, expired, partially_complete, scheduled) | [optional][readonly]
**fractionable** | Option<**bool**> | Whether the stock allows fractional quantities; null when the stock is not in the US instrument list | [optional][readonly]
**variety** | Option<**String**> |  | [optional][readonly]
**tag** | Option<**String**> |  | [optional][readonly]
**order_id** | Option<**String**> | Order id | [optional][readonly]
**instrument_key** | Option<**String**> | US instrument key | [optional][readonly]
**trading_symbol** | Option<**String**> |  | [optional][readonly]
**order_type** | Option<**OrderType**> |  (enum: MARKET, LIMIT) | [optional][readonly]
**transaction_type** | Option<**String**> |  | [optional][readonly]
**average_price** | Option<**f64**> | Average traded price in USD | [optional][readonly]
**filled_quantity** | Option<**f64**> | Traded shares | [optional][readonly]
**pending_quantity** | Option<**f64**> | Shares still to be traded | [optional][readonly]
**status_message** | Option<**String**> |  | [optional][readonly]
**status_message_raw** | Option<**String**> |  | [optional][readonly]
**order_timestamp** | Option<**String**> | When the order was placed, IST, yyyy-MM-dd HH:mm:ss | [optional][readonly]
**exchange_timestamp** | Option<**String**> | When the order was last updated, IST, yyyy-MM-dd HH:mm:ss | [optional][readonly]
**is_amo** | Option<**bool**> |  | [optional][readonly]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


