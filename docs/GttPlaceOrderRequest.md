# GttPlaceOrderRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | **Type** | Type of GTT order. It can be one of the following: SINGLE refers to a single-leg GTT order MULTIPLE refers to a multi-leg GTT order (enum: SINGLE, MULTIPLE) | 
**quantity** | **i32** | Quantity with which the order is to be placed | 
**product** | **Product** | Signifies if the order was either Intraday, Delivery or MTF (enum: I, D, MTF) | 
**rules** | [**Vec<models::GttRule>**](GttRule.md) | List of rules defining the conditions for each leg in the GTT order | 
**instrument_token** | **String** | Key of the instrument | 
**transaction_type** | **TransactionType** | Indicates whether its a buy or sell order (enum: BUY, SELL) | 

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


