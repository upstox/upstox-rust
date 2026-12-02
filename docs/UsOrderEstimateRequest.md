# UsOrderEstimateRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**quantity** | **f64** | Shares, up to 9 decimals; fractions only on fractionable stocks | 
**price** | Option<**f64**> | Limit price in USD; required for a limit order. Optional for a market order, which is estimated at the last traded price and falls back to this price | [optional]
**instrument_key** | **String** | US instrument key | 
**transaction_type** | **TransactionType** |  (enum: BUY, SELL) | 
**order_type** | **OrderType** |  (enum: MARKET, LIMIT) | 

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


