# ModifyOrderRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**quantity** | Option<**i32**> | Quantity with which the order was placed | [optional]
**validity** | **Validity** | Order validity (DAY- Day and IOC- Immediate or Cancel (IOC) order) (enum: DAY, IOC) | 
**price** | **f64** | Price at which the order was placed | 
**order_id** | **String** | The order ID for which the order must be modified | 
**order_type** | **OrderType** | Type of order. It can be one of the following MARKET refers to market order LIMILT refers to Limit Order SL refers to Stop Loss Limit SL-M refers to Stop Loss Market (enum: MARKET, LIMIT, SL, SL-M) | 
**disclosed_quantity** | Option<**i32**> | The quantity that should be disclosed in the market depth | [optional]
**trigger_price** | **f64** | If the order is a stop loss order then the trigger price to be set is mentioned here | 
**market_protection** | Option<**f64**> | Optional market price protection percentage; -1 lets the exchange decide | [optional]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


