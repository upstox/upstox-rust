# GttModifyOrderRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | **Type** | Type of GTT order. It can be one of the following: SINGLE refers to a single-leg GTT order MULTIPLE refers to a multi-leg GTT order (enum: SINGLE, MULTIPLE) | 
**quantity** | **i32** | Quantity with which the order is to be placed | 
**rules** | [**Vec<models::GttRule>**](GttRule.md) | List of rules defining the conditions for each leg in the GTT order | 
**gtt_order_id** | **String** | Unique identifier of the GTT order to be modified | 

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


