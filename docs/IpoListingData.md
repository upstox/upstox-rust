# IpoListingData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> | IPO id (slug). Pass this as the id to the IPO details and apply APIs | [optional]
**symbol** | Option<**String**> | Trading symbol of the issuer | [optional]
**name** | Option<**String**> | Name of the issuer | [optional]
**status** | Option<**Status**> | Current stage of the IPO (enum: open, closed, listed, upcoming) | [optional]
**isin** | Option<**String**> | ISIN of the issue | [optional]
**issue_type** | Option<**IssueType**> | Issue type of the IPO. `regular` is a mainboard issue (enum: regular, sme) | [optional]
**issue_size** | Option<**f64**> | Total issue size in crores | [optional]
**industry** | Option<**String**> | Industry the issuer operates in | [optional]
**minimum_price** | Option<**f64**> | Lower end of the price band, per share | [optional]
**maximum_price** | Option<**f64**> | Upper end of the price band, per share | [optional]
**bidding_start_date** | Option<**String**> | Date bidding opens, in yyyy-MM-dd | [optional]
**bidding_end_date** | Option<**String**> | Date bidding closes, in yyyy-MM-dd | [optional]
**total_subscription** | Option<**String**> | Overall subscription so far; null until the issue opens | [optional]
**investors** | Option<[**Vec<models::IpoInvestorType>**](IpoInvestorType.md)> | Investor categories the issue accepts. Empty when the listing data carries none — the IPO details API is the authoritative source | [optional]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


