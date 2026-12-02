# IpoOrderData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> | Reference id of the IPO the application was placed against | [optional]
**symbol** | Option<**String**> | Trading symbol of the issuer | [optional]
**exchange** | Option<**String**> | Exchange the application was submitted to. Casing follows the exchange feed and may vary | [optional]
**request_id** | Option<**String**> | Id of the request that created the application | [optional]
**order_id** | Option<**String**> | Application id. Pass this as order_id to the get-order and cancel-order APIs | [optional]
**status** | Option<**String**> | Lifecycle stage of the application. Known values: awaiting_mandate, ipo_allotted, ipo_not_allotted, application_deleted | [optional]
**order_status** | Option<**String**> | Outcome of the application. Known values: success, allotted, not_allotted | [optional]
**payment_status** | Option<**String**> | State of the UPI mandate backing the application. Known values: pending, mandate_accepted | [optional]
**category** | Option<**String**> | Investor category the application was placed under. IND (individual) and HNI can be applied for; EMP appears on employee-quota applications | [optional]
**issue_type** | Option<**IssueType**> | Issue type of the IPO. `regular` is a mainboard issue (enum: regular, sme) | [optional]
**reason** | Option<**String**> | Free-text reason from the exchange or registrar explaining the current status | [optional]
**upi** | Option<**String**> | UPI id the mandate was raised against | [optional]
**upi_amount_blocked** | Option<**String**> | Amount blocked in the applicant's bank account for this application, as a decimal string. Absent until the mandate is accepted | [optional]
**nse_submitted_date** | Option<**String**> | When the application was submitted to NSE, in yyyy-MM-dd'T'HH:mm:ss; null if not submitted there | [optional]
**bse_submitted_date** | Option<**String**> | When the application was submitted to BSE, in yyyy-MM-dd'T'HH:mm:ss; null if not submitted there | [optional]
**mandate_approved_date** | Option<**String**> | When the UPI mandate was approved; null until approved | [optional]
**rejection_date** | Option<**String**> | When the application was rejected; null unless rejected | [optional]
**mandate_rejection_date** | Option<**String**> | When the UPI mandate was rejected; null unless rejected | [optional]
**cancel_requested_date** | Option<**String**> | When cancellation was requested; null unless a cancellation was raised | [optional]
**cancel_accepted_date** | Option<**String**> | When cancellation was accepted; null unless the cancellation completed | [optional]
**units_allotted** | Option<**i32**> | Shares allotted. 0 until allotment completes, and on applications that were not allotted | [optional]
**bids** | Option<[**Vec<models::IpoOrderBid>**](IpoOrderBid.md)> | Bids placed in this application | [optional]
**created_at** | Option<**String**> | When the application was created, in yyyy-MM-dd'T'HH:mm:ss | [optional]
**last_updated_at** | Option<**String**> | When the application was last updated, in yyyy-MM-dd'T'HH:mm:ss | [optional]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


