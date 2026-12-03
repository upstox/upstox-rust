# UsHoldingData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**exchange** | Option<**String**> |  | [optional][readonly]
**quantity** | Option<**f64**> | Shares held | [optional][readonly]
**pnl** | Option<**f64**> | Unrealised P&L in USD: current_value minus invested_value, negated for a short | [optional][readonly]
**instrument_key** | Option<**String**> | US instrument key | [optional][readonly]
**trading_symbol** | Option<**String**> |  | [optional][readonly]
**company_name** | Option<**String**> |  | [optional][readonly]
**average_price** | Option<**f64**> | Average buy price in USD | [optional][readonly]
**available_quantity** | Option<**f64**> | Shares free to sell | [optional][readonly]
**transaction_type** | Option<**String**> | Position direction as sent by the holdings service: long or short | [optional][readonly]
**invested_value** | Option<**f64**> | quantity x average_price, in USD | [optional][readonly]
**last_price** | Option<**f64**> | Last traded price in USD; null when market data is unavailable | [optional][readonly]
**previous_close** | Option<**f64**> | Previous close in USD; null when market data is unavailable | [optional][readonly]
**current_value** | Option<**f64**> | quantity x last_price, in USD | [optional][readonly]
**day_pnl** | Option<**f64**> | Today's P&L in USD: quantity x (last_price minus previous_close), negated for a short | [optional][readonly]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


