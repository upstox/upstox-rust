# UsOrderMargin

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**brokerage** | Option<**f64**> | Upstox brokerage | [optional][readonly]
**gst** | Option<**f64**> | GST on brokerage | [optional][readonly]
**instrument_key** | Option<**String**> |  | [optional][readonly]
**transaction_type** | Option<**String**> |  | [optional][readonly]
**trade_value** | Option<**f64**> | quantity x limit price, or quantity x last traded price for a market order | [optional][readonly]
**required_margin** | Option<**f64**> | Buy: trade value + brokerage + GST. Sell: 0 | [optional][readonly]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


