# UserFundMarginData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**used_margin** | Option<**f64**> | Positive values denote the amount blocked into an Open order or position.  Negative value denotes the amount being released. | [optional][readonly]
**payin_amount** | Option<**f64**> | Instant payin will reflect here | [optional][readonly]
**span_margin** | Option<**f64**> | Amount blocked on futures and options towards SPAN | [optional][readonly]
**adhoc_margin** | Option<**f64**> | Payin amount credited through a manual process | [optional][readonly]
**notional_cash** | Option<**f64**> | The amount maintained for withdrawal | [optional][readonly]
**available_margin** | Option<**f64**> | Total margin available for trading | [optional][readonly]
**exposure_margin** | Option<**f64**> | Amount blocked on futures and options towards Exposure | [optional][readonly]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


