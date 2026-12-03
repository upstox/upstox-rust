# MutualFundOrderData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**status** | Option<**String**> | Current status of the order. | [optional]
**folio** | Option<**String**> | Folio number, when allotted. | [optional]
**fund** | Option<**String**> | Display name of the fund. | [optional]
**amount** | Option<**f64**> | Order amount. | [optional]
**variety** | Option<**String**> | Order variety or channel-specific classification, if available. | [optional]
**quantity** | Option<**f64**> | Units allotted or sold. | [optional]
**price** | Option<**f64**> | Price or NAV used for the transaction, when available. | [optional]
**order_id** | Option<**String**> | Unique order identifier. | [optional]
**exchange_order_id** | Option<**String**> | Exchange-generated order id, if available. | [optional]
**instrument_key** | Option<**String**> | ISIN of the fund, when available. | [optional]
**status_message** | Option<**String**> | Human-readable status or rejection reason. | [optional]
**order_timestamp** | Option<**String**> | Timestamp when the order was registered. | [optional]
**exchange_timestamp** | Option<**String**> | Exchange date for the order, if available. | [optional]
**settlement_id** | Option<**String**> | Exchange settlement id, if available. | [optional]
**transaction_type** | Option<**String**> | BUY or SELL. | [optional]
**purchase_type** | Option<**String**> | FRESH or ADDITIONAL for buys, when available. | [optional]
**last_price** | Option<**f64**> | Last known NAV. | [optional]
**average_price** | Option<**f64**> | Allotted or sold NAV. | [optional]
**last_price_date** | Option<**String**> | Date for which last NAV is available. | [optional]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


