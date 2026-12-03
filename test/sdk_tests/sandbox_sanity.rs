//! Port of the Python SDK's test/sdk_tests/sandbox_sanity.py against the Upstox sandbox.

mod checks;
mod data_token;

use std::process::ExitCode;

use checks::Runner;
use upstox_client::apis::{order_api, order_v3_api};
use upstox_client::models;
use upstox_client::upstox;

const IDEA_KEY: &str = "NSE_EQ|INE669E01016";

#[tokio::main]
async fn main() -> ExitCode {
    let token = data_token::sandbox_access_token();
    if token.is_empty() {
        println!("no sandbox token: set UPSTOX_SANDBOX_ACCESS_TOKEN, or SANDBOX_ACCESS_TOKEN in test/sdk_tests/data_token.rs (never commit it)");
        return ExitCode::FAILURE;
    }
    let c = &upstox::sandbox_client(token);
    let r = &mut Runner::default();

    let place = {
        use models::place_order_request::{OrderType, Product, TransactionType, Validity};
        models::PlaceOrderRequest {
            tag: Some("string".into()),
            ..models::PlaceOrderRequest::new(1, Product::D, Validity::Day, 12.0, "NSE_EQ|INE528G01035".into(),
                                             OrderType::Limit, TransactionType::Buy, 0, 0.0, false)
        }
    };
    r.show(&order_api::place_order(c, place, None).await, "", "exception in place order", true);

    let modify = {
        use models::modify_order_request::{OrderType, Validity};
        models::ModifyOrderRequest {
            quantity: Some(2),
            disclosed_quantity: Some(0),
            ..models::ModifyOrderRequest::new(Validity::Day, 0.0, "250121112512866".into(), OrderType::Market, 0.0)
        }
    };
    r.expect(&order_api::modify_order(c, modify, None).await, "modify order giving wrong response", &["UDAPI100010"]);

    let multi = {
        use models::multi_order_request::{OrderType, Product, TransactionType, Validity};
        let leg = |product, price, order_type, tag: &str, correlation_id: &str| models::MultiOrderRequest {
            tag: Some(tag.into()),
            ..models::MultiOrderRequest::new(1, product, Validity::Day, price, false, IDEA_KEY.into(), order_type,
                                             TransactionType::Buy, 0, 0.0, true, correlation_id.into())
        };
        vec![
            leg(Product::I, 0.0, OrderType::Market, "kg_python_sdk", "1"),
            leg(Product::D, 8.9, OrderType::Limit, "kg_python_sdk1", "2"),
        ]
    };
    r.show(&order_api::place_multi_order(c, multi, None, None).await, "", "Exception when calling OrderApi->place_order", true);

    r.expect(&order_api::cancel_order(c, "2501211126016789", None).await,
             "cancel order giving wrong response", &["UDAPI100010"]);

    let place_v3 = {
        use models::place_order_v3_request::{OrderType, Product, TransactionType, Validity};
        models::PlaceOrderV3Request {
            tag: Some("string".into()),
            slice: Some(true),
            ..models::PlaceOrderV3Request::new(1, Product::D, Validity::Day, 9.12, IDEA_KEY.into(), OrderType::Limit,
                                               TransactionType::Buy, 0, 0.0, true)
        }
    };
    r.show(&order_v3_api::place_order(c, place_v3, None).await, "", "Exception when calling OrderApi->place_order", true);

    let modify_v3 = {
        use models::modify_order_request::{OrderType, Validity};
        models::ModifyOrderRequest {
            quantity: Some(3),
            disclosed_quantity: Some(0),
            ..models::ModifyOrderRequest::new(Validity::Day, 9.12, "250120010373947".into(), OrderType::Limit, 0.0)
        }
    };
    r.expect(&order_v3_api::modify_order(c, modify_v3, None).await,
             "modify order giving wrong response", &["UDAPI100010"]);

    // Python cancels the order id it last assigned, 25012112309073
    r.expect(&order_v3_api::cancel_order(c, "25012112309073", None).await,
             "cancel order giving wrong response", &["UDAPI100010"]);

    if r.finish() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
