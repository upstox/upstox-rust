# CancelOrExitMultiOrderResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**status** | Option<**Status**> |  (enum: success, error, partial_success) | [optional]
**data** | Option<[**models::CancelOrExitMultiOrderData**](CancelOrExitMultiOrderData.md)> | Response data for cancel or exit order request | [optional]
**errors** | Option<[**Vec<models::CancelOrExitOrderErrorData>**](CancelOrExitOrderErrorData.md)> | Error data for cancel or exit order request | [optional]
**summary** | Option<[**models::BatchExecutionSummary**](BatchExecutionSummary.md)> | Execution summary for cancel or exit order request | [optional]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


