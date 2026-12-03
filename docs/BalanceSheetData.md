# BalanceSheetData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | Option<**String**> | Report type: consolidated or standalone | [optional][readonly]
**time_period** | Option<**String**> | Time period: yearly or quarterly | [optional][readonly]
**units_in** | Option<**String**> | Unit of monetary values | [optional][readonly]
**history** | Option<[**Vec<models::BalanceSheetHistoryItem>**](BalanceSheetHistoryItem.md)> | Historical balance sheet entries | [optional][readonly]
**full_statement** | Option<[**Vec<models::FinancialStatementEntry>**](FinancialStatementEntry.md)> | List of financial statement balance sheet items with historical values | [optional][readonly]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


