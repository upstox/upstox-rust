# UsFundsData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**cash** | Option<**f64**> | Cash in the wallet | [optional][readonly]
**available_to_trade** | Option<**f64**> | Buying power; includes unsettled instant-funding credit | [optional][readonly]
**available_to_withdraw** | Option<**f64**> | Settled cash that can be withdrawn | [optional][readonly]
**unsettled_cash** | Option<**f64**> | Cash not yet settled: cash minus available_to_withdraw | [optional][readonly]
**exchange_rate** | Option<**f64**> | Indicative USD to INR rate, for display only | [optional][readonly]
**available_to_trade_inr** | Option<**f64**> | available_to_trade x exchange_rate | [optional][readonly]
**available_to_withdraw_inr** | Option<**f64**> | available_to_withdraw x exchange_rate | [optional][readonly]
**cash_inr** | Option<**f64**> | cash x exchange_rate | [optional][readonly]
**unsettled_cash_inr** | Option<**f64**> | unsettled_cash x exchange_rate | [optional][readonly]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


