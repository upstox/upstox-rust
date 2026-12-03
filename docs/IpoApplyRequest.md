# IpoApplyRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | IPO id (slug) to apply for, as returned in `id` by the IPO listing and details APIs | 
**upi** | **String** | UPI id used to block the application amount | 
**category** | **Category** | Investor category to apply under. Must be one the issue accepts — see `investors[].category` in the IPO details API (enum: IND, HNI) | 
**bids** | [**Vec<models::IpoBidRequest>**](IpoBidRequest.md) | List of bids for the application (1 to 3 bids) | 

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


