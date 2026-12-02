# PositionData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**exchange** | Option<**Exchange**> | Exchange to which the order is associated (enum: NSE, NFO, CDS, BSE, BFO, BCD, MCX, NSCOM, NSE_EG) | [optional][readonly]
**multiplier** | Option<**f64**> | The quantity/lot size multiplier used for calculating P&Ls | [optional][readonly]
**value** | Option<**f64**> | Net value of the position | [optional][readonly]
**pnl** | Option<**f64**> | Profit and loss - net returns on the position | [optional][readonly]
**product** | Option<**String**> | Shows if the order was either Intraday, Delivery, CO or OCO | [optional][readonly]
**instrument_token** | Option<**String**> | Key issued by Upstox for the instrument | [optional][readonly]
**average_price** | Option<**f64**> | Average price at which the net position quantity was acquired | [optional][readonly]
**buy_value** | Option<**f64**> | Net value of the bought quantities | [optional][readonly]
**overnight_quantity** | Option<**i32**> | Quantity held previously and carried forward over night | [optional][readonly]
**day_buy_value** | Option<**f64**> | Amount at which the quantity is bought during the day | [optional][readonly]
**day_buy_price** | Option<**f64**> | Average price at which the day qty was bought. Default is empty string | [optional][readonly]
**overnight_buy_amount** | Option<**f64**> | Amount at which the quantity was bought in the previous session | [optional][readonly]
**overnight_buy_quantity** | Option<**i32**> | Quantity bought in the previous session | [optional][readonly]
**day_buy_quantity** | Option<**i32**> | Quantity bought during the day | [optional][readonly]
**day_sell_value** | Option<**f64**> | Amount at which the quantity is sold during the day | [optional][readonly]
**day_sell_price** | Option<**f64**> | Average price at which the day quantity was sold | [optional][readonly]
**overnight_sell_amount** | Option<**f64**> | Amount at which the quantity was sold in the previous session | [optional][readonly]
**overnight_sell_quantity** | Option<**i32**> | Quantity sold short in the previous session | [optional][readonly]
**day_sell_quantity** | Option<**i32**> | Quantity sold during the day | [optional][readonly]
**quantity** | Option<**i32**> | Quantity left after nullifying Day and CF buy quantity towards Day and CF sell quantity | [optional][readonly]
**last_price** | Option<**f64**> | Last traded market price of the instrument | [optional][readonly]
**unrealised** | Option<**f64**> | Day PnL generated against open positions | [optional][readonly]
**realised** | Option<**f64**> | Day PnL generated against closed positions | [optional][readonly]
**sell_value** | Option<**f64**> | Net value of the sold quantities | [optional][readonly]
**tradingsymbol** | Option<**String**> | Shows the trading symbol of the instrument | [optional][readonly]
**trading_symbol** | Option<**String**> | Shows the trading symbol of the instrument | [optional][readonly]
**close_price** | Option<**f64**> | Closing price of the instrument from the last trading day | [optional][readonly]
**buy_price** | Option<**f64**> | Average price at which quantities were bought | [optional][readonly]
**sell_price** | Option<**f64**> | Average price at which quantities were sold | [optional][readonly]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


