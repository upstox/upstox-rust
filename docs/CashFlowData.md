# CashFlowData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | Option<**String**> | Report type: consolidated or standalone | [optional][readonly]
**time_period** | Option<**String**> | Time period: yearly or quarterly | [optional][readonly]
**units_in** | Option<**String**> | Unit of monetary values | [optional][readonly]
**cash_flow** | Option<[**Vec<models::CashFlowEntry>**](CashFlowEntry.md)> | Cash flow entries grouped by type (Operating, Investing, Financing) | [optional][readonly]
**full_statement** | Option<[**Vec<models::FinancialStatementEntry>**](FinancialStatementEntry.md)> | List of financial statement cash flow items with historical values | [optional][readonly]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


