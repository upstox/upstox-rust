# TradeWiseProfitAndLossData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**quantity** | Option<**f64**> | The quantity of stock traded | [optional][readonly]
**isin** | Option<**String**> | ISIN of the stock | [optional][readonly]
**scrip_name** | Option<**String**> | Name of the scrip traded | [optional][readonly]
**trade_type** | Option<**String**> | FUT - Futures   OPT - Options    EQ - Equity | [optional][readonly]
**buy_date** | Option<**String**> | The date on which the stock was bought | [optional][readonly]
**buy_average** | Option<**f64**> | The average rate at which each quantity of the stock was bought | [optional][readonly]
**sell_date** | Option<**String**> | The date on which the stock was sold | [optional][readonly]
**sell_average** | Option<**f64**> | The average rate at which each quantity of the stock was sold | [optional][readonly]
**buy_amount** | Option<**f64**> | Total buy amount | [optional][readonly]
**sell_amount** | Option<**f64**> | Total sell amount | [optional][readonly]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


