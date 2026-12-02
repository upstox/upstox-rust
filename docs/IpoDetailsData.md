# IpoDetailsData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> | IPO id (slug). Pass this as the id to the apply API | [optional]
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
**daily_start_time** | Option<**String**> | Time bidding opens each day, in HH:mm IST | [optional]
**daily_end_time** | Option<**String**> | Time bidding closes each day, in HH:mm IST | [optional]
**face_value** | Option<**f64**> | Face value of one share | [optional]
**tick_size** | Option<**f64**> | Minimum price increment for a bid | [optional]
**lot_size** | Option<**i32**> | Number of shares in one lot | [optional]
**minimum_quantity** | Option<**i32**> | Smallest quantity that can be bid for; bids must be in multiples of the lot size | [optional]
**cut_off_price** | Option<**f64**> | Cut-off price for retail applications | [optional]
**listing_price** | Option<**f64**> | Price the share listed at; null until listing | [optional]
**listing_exchange** | Option<**String**> | Exchange(s) the issue lists on. Comma-separated when the issue lists on more than one | [optional]
**rhp_url** | Option<**String**> | Link to the Red Herring Prospectus | [optional]
**drhp_url** | Option<**String**> | Link to the Draft Red Herring Prospectus | [optional]
**timeline** | Option<[**models::IpoTimeline**](IpoTimeline.md)> | Key dates for the issue, from pre-apply through listing | [optional]
**registrar_info** | Option<[**models::IpoRegistrarInfo**](IpoRegistrarInfo.md)> | Registrar handling the issue | [optional]
**total_subscription** | Option<**String**> | Overall subscription so far; null until the issue opens | [optional]
**investors** | Option<[**Vec<models::IpoInvestorType>**](IpoInvestorType.md)> | Investor categories the issue accepts | [optional]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


