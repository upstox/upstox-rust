# ProfileData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**email** | Option<**String**> | E-mail address of the user | [optional][readonly]
**exchanges** | Option<**Vec<Exchanges>**> | Lists the exchanges to which the user has access (enum: NSE, NFO, CDS, BSE, BFO, BCD, MCX, NSCOM, NSE_EG) | [optional][readonly]
**products** | Option<**Vec<Products>**> | Lists the products types to which the user has access (enum: I, D, CO, OCO, MTF) | [optional][readonly]
**broker** | Option<**String**> | The broker ID | [optional][readonly]
**user_id** | Option<**String**> | Uniquely identifies the user | [optional][readonly]
**user_name** | Option<**String**> | Name of the user | [optional][readonly]
**order_types** | Option<**Vec<OrderTypes>**> | Order types enabled for the user (enum: MARKET, LIMIT, SL, SL-M) | [optional][readonly]
**user_type** | Option<**String**> |   Identifies the user's registered role at the broker. This will be individual for all retail users | [optional][readonly]
**poa** | Option<**bool**> |   To depict if the user has given power of attorney for transactions | [optional][readonly]
**ddpi** | Option<**bool**> |   Indicates if DDPI is enabled for trading | [optional][readonly]
**is_active** | Option<**bool**> |   Whether the status of account is active or not | [optional][readonly]

[Back to Model list] [Back to API list] [Back to README]


