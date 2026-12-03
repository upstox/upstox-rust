# GttRule

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**strategy** | **Strategy** | Defines the strategy for the GTT order leg: ENTRY - First leg order STOPLOSS - Stop-loss order TARGET - Target order (enum: ENTRY, STOPLOSS, TARGET) | 
**trigger_type** | **TriggerType** | Trigger type for each leg of the order (enum: ABOVE, BELOW, IMMEDIATE) | 
**trigger_price** | **f64** | Trigger price for the GTT order leg | 
**trailing_gap** | Option<**f64**> | Optional parameter defining the trailing gap for the GTT order | [optional]
**market_protection** | Option<**f64**> | Optional parameter defining the market protection percentage for the GTT order | [optional]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


