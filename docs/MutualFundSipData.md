# MutualFundSipData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**fund** | Option<**String**> | Display name of the fund. | [optional]
**status** | Option<**String**> | ACTIVE, PAUSED, or CANCELLED. | [optional]
**created** | Option<**String**> | Timestamp when the SIP was registered. | [optional]
**frequency** | Option<**String**> | Frequency (e.g. monthly, weekly). | [optional]
**instalments** | Option<**i64**> | Total number of instalments when applicable; -1 if open-ended. | [optional]
**sip_id** | Option<**String**> | Unique SIP identifier. | [optional]
**sip_reg_number** | Option<**String**> | SIP registration number when available. | [optional]
**instrument_key** | Option<**String**> | ISIN of the fund, when available. | [optional]
**dividend_type** | Option<**String**> | Dividend option when available (e.g. growth, idcw). | [optional]
**transaction_type** | Option<**String**> | BUY or SELL. | [optional]
**next_instalment** | Option<**String**> | Next instalment date. | [optional]
**instalment_amount** | Option<**f64**> | Amount per instalment. | [optional]
**last_instalment** | Option<**String**> | Last triggered instalment timestamp. | [optional]
**pending_instalments** | Option<**i64**> | Pending instalments when applicable. | [optional]
**instalment_day** | Option<**i64**> | Day of month for monthly SIPs when applicable. | [optional]
**completed_instalments** | Option<**i64**> | Completed instalment count when available. | [optional]
**trigger_price** | Option<**f64**> | Trigger price when applicable. | [optional]
**sip_type** | Option<**String**> | SIP channel/type (e.g. sip, amc_sip). | [optional]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


