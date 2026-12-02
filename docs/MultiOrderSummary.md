# MultiOrderSummary

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**total** | Option<**i32**> | The total number of order lines present in the payload. | [optional][readonly]
**success** | Option<**i32**> | The number of order lines that were successfully placed without any errors. | [optional][readonly]
**error** | Option<**i32**> | The number of order lines that encountered errors during processing, despite their payloads being valid. | [optional][readonly]
**payload_error** | Option<**i32**> | The number of order lines with payload errors, indicating formatting or data validity issues.<br/><br/><b>Note</b>: Orders are processed only if the entire batch is free of payload_error, ensuring error-free transactions. | [optional][readonly]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


