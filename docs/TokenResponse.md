# TokenResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**email** | Option<**String**> | E-mail address of the user | [optional][readonly]
**exchanges** | Option<**Vec&lt;Exchanges&gt;**> | Lists the exchanges to which the user has access (enum: NSE, NFO, CDS, BSE, BFO, BCD, MCX, NSCOM, NSE_EG) | [optional][readonly]
**products** | Option<**Vec&lt;Products&gt;**> | Lists the products types to which the user has access (enum: I, D, CO, OCO, MTF) | [optional][readonly]
**broker** | Option<**String**> | The broker ID | [optional][readonly]
**user_id** | Option<**String**> | Uniquely identifies the user | [optional][readonly]
**user_name** | Option<**String**> | Name of the user | [optional][readonly]
**order_types** | Option<**Vec&lt;OrderTypes&gt;**> | Order types enabled for the user (enum: MARKET, LIMIT, SL, SL-M) | [optional][readonly]
**user_type** | Option<**String**> |   Identifies the user's registered role at the broker. This will be individual for all retail users | [optional][readonly]
**poa** | Option<**bool**> |   To depict if the user has given power of attorney for transactions | [optional][readonly]
**ddpi** | Option<**bool**> |   Indicates if DDPI is enabled for trading | [optional][readonly]
**is_active** | Option<**bool**> |   Whether the status of account is active or not | [optional][readonly]
**access_token** | Option<**String**> | The authentication token that is to used with every subsequent API requests | [optional][readonly]
**extended_token** | Option<**String**> | An extended authentication token with a prolonged validity period, intended for specific API requests. Ensure you use this token only with the designated set of APIs. | [optional][readonly]
**expires_in** | Option<**i32**> | The number of seconds until the access token expires | [optional][readonly]
**token_type** | Option<**String**> | The type of token | [optional][readonly]
**refresh_token** | Option<**String**> | The refresh token that can be used to refresh the access token | [optional][readonly]
**refresh_token_expires_in** | Option<**i32**> | The number of seconds until the refresh token expires | [optional][readonly]

[[Back to Model list]](API_REFERENCE.md#documentation-for-models) [[Back to API list]](API_REFERENCE.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


