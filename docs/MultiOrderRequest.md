# MultiOrderRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**quantity** | **i32** | Quantity with which the order is to be placed | 
**product** | **Product** | Signifies if the order was either Intraday, Delivery, CO or OCO (enum: I, D) | 
**validity** | **Validity** | It can be one of the following - DAY(default), IOC (enum: DAY, IOC) | 
**price** | **f64** | Price at which the order will be placed | 
**tag** | Option<**String**> |  | [optional]
**slice** | **bool** | To divide the order line based on predefined exchange definitions | 
**instrument_token** | **String** | Key of the instrument | 
**order_type** | **OrderType** | Type of order. It can be one of the following MARKET refers to market order LIMIT refers to Limit Order SL refers to Stop Loss Limit SL-M refers to Stop Loss Market (enum: MARKET, LIMIT, SL, SL-M) | 
**transaction_type** | **TransactionType** | Indicates whether its a buy or sell order (enum: BUY, SELL) | 
**disclosed_quantity** | **i32** | The quantity that should be disclosed in the market depth | 
**trigger_price** | **f64** | If the order is a stop loss order then the trigger price to be set is mentioned here | 
**is_amo** | **bool** | Signifies if the order is an After Market Order | 
**correlation_id** | **String** | A unique identifier for tracking individual orders within the batch | 
**market_protection** | Option<**f64**> | Optional parameter defining the market protection percentage for the multi order | [optional]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


