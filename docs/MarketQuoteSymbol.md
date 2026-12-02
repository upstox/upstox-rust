# MarketQuoteSymbol

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ohlc** | Option<[**models::Ohlc**](Ohlc.md)> |  | [optional]
**depth** | Option<[**models::DepthMap**](DepthMap.md)> |  | [optional]
**timestamp** | Option<**String**> | Time in milliseconds at which the feeds was updated | [optional][readonly]
**instrument_token** | Option<**String**> | Key issued by Upstox for the instrument | [optional][readonly]
**symbol** | Option<**String**> | Shows the trading symbol of the instrument | [optional][readonly]
**last_price** | Option<**f64**> | The last traded price of symbol | [optional][readonly]
**volume** | Option<**i64**> | The volume traded today on symbol | [optional][readonly]
**average_price** | Option<**f64**> | Average price | [optional][readonly]
**oi** | Option<**f64**> | Total number of outstanding contracts held by market participants exchange-wide (only F&O) | [optional][readonly]
**net_change** | Option<**f64**> | The absolute change from yesterday's close to last traded price | [optional][readonly]
**total_buy_quantity** | Option<**f64**> | The total number of bid quantity available for trading | [optional][readonly]
**total_sell_quantity** | Option<**f64**> | The total number of ask quantity available for trading | [optional][readonly]
**lower_circuit_limit** | Option<**f64**> | The lower circuit of symbol | [optional][readonly]
**upper_circuit_limit** | Option<**f64**> | The upper circuit of symbol | [optional][readonly]
**last_trade_time** | Option<**String**> | Time in milliseconds at which last trade happened | [optional][readonly]
**oi_day_high** | Option<**f64**> |  | [optional][readonly]
**oi_day_low** | Option<**f64**> |  | [optional][readonly]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


