# BrokerageData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**total** | Option<**f64**> | Total charges for the order | [optional][readonly]
**brokerage** | Option<**f64**> | Brokerage charges for the order | [optional][readonly]
**taxes** | Option<[**models::BrokerageTaxes**](BrokerageTaxes.md)> | Taxes levied on order | [optional][readonly]
**other_taxes** | Option<[**models::OtherTaxes**](OtherTaxes.md)> | Other charges levied | [optional][readonly]
**other_charges** | Option<[**models::OtherTaxes**](OtherTaxes.md)> |  | [optional]
**dp_plan** | Option<[**models::DpPlan**](DpPlan.md)> |  | [optional]

[Back to Model list] [Back to API list] [Back to README]


