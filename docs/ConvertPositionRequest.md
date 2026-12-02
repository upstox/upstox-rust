# ConvertPositionRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**instrument_token** | **String** | Key of the instrument | 
**new_product** | **NewProduct** | Indicates the new product to use for the convert positions (enum: I, D, CO, OCO, MTF) | 
**old_product** | **OldProduct** | Indicates the old product to use for the convert positions (enum: I, D, CO, OCO, MTF) | 
**transaction_type** | **TransactionType** | Indicates whether its a buy(b) or sell(s) order (enum: BUY, SELL) | 
**quantity** | **i32** | Quantity with which the position to convert | 

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


