# OrderData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**exchange** | Option<**Exchange**> | Exchange to which the order is associated (enum: NSE, NFO, CDS, BSE, BFO, BCD, MCX, NSCOM, NSE_EG) | [optional][readonly]
**price** | Option<**f64**> | Price at which the order was placed | [optional][readonly]
**product** | Option<**Product**> | Shows if the order was either Intraday, Delivery, CoverOrder or OneCancelsOther (enum: I, D, CO, OCO, MTF) | [optional][readonly]
**quantity** | Option<**i32**> | Quantity with which the order was placed | [optional][readonly]
**status** | Option<**String**> | Indicates the current status of the order. Valid order status’ are outlined in the table below | [optional][readonly]
**tag** | Option<**String**> | Tag to uniquely identify an order | [optional][readonly]
**validity** | Option<**Validity**> | Order validity (DAY- Day and IOC- Immediate or Cancel (IOC) order) (enum: DAY, IOC, EOS) | [optional][readonly]
**average_price** | Option<**f64**> | Average price at which the qty got traded | [optional][readonly]
**disclosed_quantity** | Option<**i32**> | The quantity that should be disclosed in the market depth | [optional][readonly]
**exchange_order_id** | Option<**String**> | Unique order ID assigned by the exchange for the order placed | [optional][readonly]
**exchange_timestamp** | Option<**String**> | User readable time at which the order was placed or updated | [optional][readonly]
**instrument_token** | Option<**String**> | Identifier issued by Upstox used for subscribing to live market quotes | [optional][readonly]
**is_amo** | Option<**bool**> | Signifies if the order is an After Market Order | [optional][readonly]
**status_message** | Option<**String**> | Indicates the reason when any order is rejected, not modified or cancelled | [optional][readonly]
**order_id** | Option<**String**> | Unique order ID assigned internally for the order placed | [optional][readonly]
**order_request_id** | Option<**String**> | Apart from 1st order it shows the count of how many requests were sent | [optional][readonly]
**order_type** | Option<**OrderType**> | Type of order. It can be one of the following MARKET refers to market order<br>LIMIT refers to Limit Order<br>SL refers to Stop Loss Limit<br>SL-M refers to Stop loss market (enum: MARKET, LIMIT, SL, SL-M) | [optional][readonly]
**parent_order_id** | Option<**String**> | In case the order is part of the second or third leg of a CO or OCO, the parent order ID is indicated here | [optional][readonly]
**tradingsymbol** | Option<**String**> | Shows the trading symbol of the instrument | [optional][readonly]
**trading_symbol** | Option<**String**> | Shows the trading symbol of the instrument | [optional][readonly]
**order_timestamp** | Option<**String**> | User readable timestamp at which the order was placed | [optional][readonly]
**filled_quantity** | Option<**i32**> | The total quantity traded from this particular order | [optional][readonly]
**transaction_type** | Option<**TransactionType**> | Indicates whether the order was a buy or sell order (enum: BUY, SELL) | [optional][readonly]
**trigger_price** | Option<**f64**> | If the order was a stop loss order then the trigger price set is mentioned here | [optional][readonly]
**placed_by** | Option<**String**> | Uniquely identifies the user | [optional][readonly]
**variety** | Option<**String**> | Order complexity | [optional][readonly]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


