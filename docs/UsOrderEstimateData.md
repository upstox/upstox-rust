# UsOrderEstimateData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**brokerage** | Option<**f64**> | Upstox brokerage | [optional][readonly]
**gst** | Option<**f64**> | GST on brokerage | [optional][readonly]
**trade_value** | Option<**f64**> | quantity x limit price, or quantity x last traded price for a market order (the request price when there is no last traded price) | [optional][readonly]
**regulatory_fee** | Option<**f64**> | Regulatory fee as charged by the order service | [optional][readonly]
**taf_fee** | Option<**f64**> | FINRA trading activity fee | [optional][readonly]
**cat_fee** | Option<**f64**> | Consolidated audit trail fee | [optional][readonly]
**total_charges** | Option<**f64**> | Sum of the charges above | [optional][readonly]
**estimated_total** | Option<**f64**> | Buy: trade value plus charges. Sell: trade value minus charges. Null when the estimate carries no charges | [optional][readonly]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


