# MultiOrderResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**status** | Option<**Status**> |  (enum: success, error, partial_success) | [optional]
**data** | Option<[**Vec<models::MultiOrderData>**](MultiOrderData.md)> | Response data for multi order request | [optional]
**errors** | Option<[**Vec<models::MultiOrderError>**](MultiOrderError.md)> | Error details for multi order request | [optional]
**summary** | Option<[**models::MultiOrderSummary**](MultiOrderSummary.md)> | Execution summary for multi order request | [optional]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


