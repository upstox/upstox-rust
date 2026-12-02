# MarketQuoteSymbolV3

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ohlc** | Option<[**models::OhlcV3**](OhlcV3.md)> |  | [optional]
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
**oi_day_high** | Option<**f64**> | The highest open interest recorded on symbol during the day | [optional][readonly]
**oi_day_low** | Option<**f64**> | The lowest open interest recorded on symbol during the day | [optional][readonly]
**prev_close_price** | Option<**f64**> | The close price of the symbol from the previous session of trading | [optional][readonly]
**year_high** | Option<**f64**> | The highest price of the symbol over the trailing year | [optional][readonly]
**year_low** | Option<**f64**> | The lowest price of the symbol over the trailing year | [optional][readonly]
**previous_oi** | Option<**f64**> | The open interest of the symbol from the previous session (only F&O) | [optional][readonly]
**indicative_equilibrium_price** | Option<**f64**> | The indicative equilibrium price discovered during the call auction session | [optional][readonly]
**reference_price** | Option<**f64**> | The reference price against which the call auction price band is applied | [optional][readonly]
**indicative_equilibrium_quantity** | Option<**i64**> | The indicative equilibrium quantity matched at the indicative equilibrium price | [optional][readonly]
**indicative_imbalance_quantity_total** | Option<**i64**> | The total indicative imbalance quantity in the call auction order book | [optional][readonly]
**indicative_imbalance_quantity_market** | Option<**i64**> | The market-order component of the indicative imbalance quantity in the call auction order book | [optional][readonly]
**cas_eligible** | Option<**bool**> | Whether the symbol is eligible for the call auction session | [optional][readonly]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


