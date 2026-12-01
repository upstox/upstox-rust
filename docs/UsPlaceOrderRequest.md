# UsPlaceOrderRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**quantity** | Option<**f64**> | Shares, up to 9 decimals; fractions only on fractionable stocks | [optional]
**amount** | Option<**f64**> | USD to invest, up to 2 decimals | [optional]
**price** | Option<**f64**> | Limit price in USD; not allowed for a market order | [optional]
**validity** | **Validity** |  (enum: DAY) | 
**tag** | Option<**String**> | Free-form order tag, up to 40 characters | [optional]
**instrument_key** | **String** | US instrument key | 
**transaction_type** | **TransactionType** |  (enum: BUY, SELL) | 
**order_type** | **OrderType** |  (enum: MARKET, LIMIT) | 

[Back to Model list] [Back to API list] [Back to README]


