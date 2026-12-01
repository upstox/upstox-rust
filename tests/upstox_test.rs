//! Routing, sandbox and header checks against an in-process HTTP listener (no network).
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use upstox_client::apis::{order_api, order_v3_api, user_api, Error};
use upstox_client::upstox;

async fn serve_one(body: &'static str) -> (String, tokio::task::JoinHandle<String>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let handle = tokio::spawn(async move {
        let (mut sock, _) = listener.accept().await.unwrap();
        let mut buf = vec![0u8; 65536];
        let n = sock.read(&mut buf).await.unwrap();
        let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
        sock.write_all(resp.as_bytes()).await.unwrap();
        String::from_utf8_lossy(&buf[..n]).to_string()
    });
    (base, handle)
}

#[test]
fn hft_routing() {
    let c = upstox::client("t");
    let route = |p: &str| upstox::base_path::<()>(&c, p).ok().unwrap().to_owned();
    assert_eq!(route("/v2/order/place"), upstox::ORDER_BASE_PATH);
    assert_eq!(route("/v3/order/modify"), upstox::ORDER_BASE_PATH);
    assert_eq!(route("/v2/order/multi/place"), upstox::DEFAULT_BASE_PATH);
    assert_eq!(route("/v3/order/gtt/cancel"), upstox::DEFAULT_BASE_PATH);
    assert_eq!(route("/v2/us/order/place"), upstox::DEFAULT_BASE_PATH);
    assert_eq!(route("/v2/user/profile"), upstox::DEFAULT_BASE_PATH);
}

#[tokio::test]
async fn sandbox_blocks_unsupported_calls() {
    let c = upstox::sandbox_client("t");
    assert!(matches!(user_api::get_profile(&c).await, Err(Error::Io(_))));
    assert_eq!(upstox::base_path::<()>(&c, "/v3/order/place").ok().unwrap(), upstox::SANDBOX_BASE_PATH);
}

#[tokio::test]
async fn headers_and_profile() {
    let (base, srv) = serve_one(r#"{"status":"success","data":{"user_name":"Test User"}}"#).await;
    let mut c = upstox::client("test-token");
    c.base_path = base;
    let r = user_api::get_profile(&c).await.unwrap();
    let req = srv.await.unwrap().to_lowercase();
    assert!(req.starts_with("get /v2/user/profile "), "{req}");
    assert!(req.contains("authorization: bearer test-token\r\n"), "{req}");
    assert!(req.contains("x-upstox-sdk-language: rust\r\n"), "{req}");
    assert!(req.contains(&format!("x-upstox-sdk-version: {}\r\n", upstox::SDK_VERSION)), "{req}");
    assert!(req.contains(&format!("user-agent: upstox-rust/{}\r\n", upstox::SDK_VERSION)), "{req}");
    assert_eq!(r.data.unwrap().user_name.as_deref(), Some("Test User"));
}

#[tokio::test]
async fn algo_name_and_double_price() {
    let (base, srv) = serve_one(r#"{"status":"success","data":{"order_ids":["1"]}}"#).await;
    let mut c = upstox::client("t");
    c.base_path = base;
    let body: upstox_client::models::PlaceOrderV3Request = serde_json::from_str(r#"{"quantity":1,"product":"D","validity":"DAY","price":2345.65,
        "instrument_token":"NSE_EQ|INE669E01016","order_type":"LIMIT","transaction_type":"BUY","disclosed_quantity":0,"trigger_price":0,"is_amo":false}"#).unwrap();
    order_v3_api::place_order(&c, body, Some("my-algo")).await.unwrap();
    let req = srv.await.unwrap();
    assert!(req.starts_with("POST /v3/order/place "), "{req}");
    assert!(req.to_lowercase().contains("x-algo-name: my-algo\r\n"), "{req}");
    assert!(req.contains("\"price\":2345.65"), "{req}");
    let _ = order_api::place_order; // v2 keeps its own place_order
}

#[test]
fn custom_base_path_disables_hft() {
    let mut c = upstox::client("t");
    c.base_path = "https://proxy.example.com".to_owned();
    assert_eq!(upstox::base_path::<()>(&c, "/v2/order/place").ok().unwrap(), "https://proxy.example.com");
}

#[tokio::test]
async fn error_body_kept() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let body = r#"{"status":"error","errors":[{"errorCode":"UDAPI100050","message":"Invalid token used to access API"}]}"#;
    let srv = tokio::spawn(async move {
        let (mut sock, _) = listener.accept().await.unwrap();
        let mut buf = vec![0u8; 65536];
        let _ = sock.read(&mut buf).await.unwrap();
        let resp = format!("HTTP/1.1 401 Unauthorized\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
        sock.write_all(resp.as_bytes()).await.unwrap();
    });
    let mut c = upstox::client("bad");
    c.base_path = base;
    match user_api::get_profile(&c).await {
        Err(Error::ResponseError(r)) => {
            assert_eq!(r.status.as_u16(), 401);
            assert!(r.content.contains("UDAPI100050"), "{}", r.content);
        }
        other => panic!("expected a 401 ResponseError, got {other:?}"),
    }
    srv.await.unwrap();
}
