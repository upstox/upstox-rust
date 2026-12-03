# UsMarginData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**margins** | Option<[**Vec<models::UsOrderMargin>**](UsOrderMargin.md)> | One entry per order, in request order | [optional][readonly]
**shortfall** | Option<**f64**> | required_margin minus available_to_invest, never below 0 | [optional][readonly]
**sufficient** | Option<**bool**> | Whether available_to_invest covers required_margin | [optional][readonly]
**required_margin** | Option<**f64**> | Sum of required margin across the orders | [optional][readonly]
**available_to_invest** | Option<**f64**> | Buying power in the US wallet | [optional][readonly]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


