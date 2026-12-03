# TradeData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**exchange** | Option<**Exchange**> | Exchange to which the order is associated (enum: NSE, NFO, CDS, BSE, BFO, BCD, MCX, NSCOM, NSE_EG) | [optional][readonly]
**product** | Option<**Product**> | Shows if the order was either Intraday, Delivery, CO or OCO (enum: I, D, CO, OCO, MTF) | [optional][readonly]
**tradingsymbol** | Option<**String**> | Shows the trading symbol which could be a combination of symbol name, instrument, expiry date etc | [optional][readonly]
**trading_symbol** | Option<**String**> | Shows the trading symbol which could be a combination of symbol name, instrument, expiry date etc | [optional][readonly]
**instrument_token** | Option<**String**> | Identifier issued by Upstox used for subscribing to live market quotes | [optional][readonly]
**order_type** | Option<**OrderType**> | Type of order. It can be one of the following MARKET refers to market order<br>LIMIT refers to Limit Order<br>SL refers to Stop Loss Limit<br>SL-M refers to Stop loss market (enum: MARKET, LIMIT, SL, SL-M) | [optional][readonly]
**transaction_type** | Option<**TransactionType**> | Indicates whether the order was a buy or sell order (enum: BUY, SELL) | [optional][readonly]
**quantity** | Option<**i32**> | The total quantity traded from this particular order | [optional][readonly]
**exchange_order_id** | Option<**String**> | Unique order ID assigned by the exchange for the order placed | [optional][readonly]
**order_id** | Option<**String**> | Unique order ID assigned internally for the order placed | [optional][readonly]
**exchange_timestamp** | Option<**String**> | User readable time at when the trade occurred | [optional][readonly]
**average_price** | Option<**f64**> | Price at which the traded quantity is traded | [optional][readonly]
**trade_id** | Option<**String**> | Trade ID generated from exchange towards traded transaction | [optional][readonly]
**order_ref_id** | Option<**String**> | The order reference ID for which the order must be modified | [optional][readonly]
**order_timestamp** | Option<**String**> | User readable timestamp at which the order was placed | [optional][readonly]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


