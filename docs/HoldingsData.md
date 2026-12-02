# HoldingsData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**isin** | Option<**String**> | The standard ISIN representing stocks listed on multiple exchanges | [optional][readonly]
**cnc_used_quantity** | Option<**i32**> | Quantity either blocked towards open or completed order | [optional][readonly]
**collateral_type** | Option<**String**> | Category of collateral assigned by RMS | [optional][readonly]
**company_name** | Option<**String**> | Name of the company | [optional][readonly]
**haircut** | Option<**f64**> | This is the haircut percentage applied from RMS (applicable incase of collateral) | [optional][readonly]
**product** | Option<**String**> | Shows if the order was either Intraday, Delivery, CO or OCO | [optional][readonly]
**quantity** | Option<**i32**> | The total holding qty | [optional][readonly]
**tradingsymbol** | Option<**String**> | Shows the trading symbol of the instrument | [optional][readonly]
**last_price** | Option<**f64**> | The last traded price of the instrument | [optional][readonly]
**close_price** | Option<**f64**> | Closing price of the instrument from the last trading day | [optional][readonly]
**pnl** | Option<**f64**> | Profit and Loss | [optional][readonly]
**day_change** | Option<**f64**> | Day's change in absolute value for the stock | [optional][readonly]
**day_change_percentage** | Option<**f64**> | Day's change in percentage for the stock | [optional][readonly]
**instrument_token** | Option<**String**> | Key issued by Upstox for the instrument | [optional][readonly]
**average_price** | Option<**f64**> | Average price at which the net holding quantity was acquired | [optional][readonly]
**collateral_quantity** | Option<**i32**> | Quantity marked as collateral by RMS on users request | [optional][readonly]
**collateral_update_quantity** | Option<**i32**> |  | [optional][readonly]
**trading_symbol** | Option<**String**> | Shows the trading symbol of the instrument | [optional][readonly]
**t1_quantity** | Option<**i32**> | Quantity on T+1 day after order execution | [optional][readonly]
**exchange** | Option<**Exchange**> | Exchange of the trading symbol (enum: NSE, NFO, CDS, BSE, BFO, BCD, MCX, NSCOM, NSE_EG) | [optional][readonly]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


