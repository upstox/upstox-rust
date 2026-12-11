//! Offline tests for the WebSocket feeder, using a loopback mock of the authorize endpoint and the feed socket.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use prost::Message as _;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::WebSocketStream;

use upstox_client::feeder::proto::{feed, Feed, FeedResponse, Ltpc, MarketInfo, StatusInfo, Type};
use upstox_client::feeder::{
    build_request, decode_feed, FeederError, MarketDataStreamerV3, Mode, PortfolioDataStreamer, RequestMethod,
};
use upstox_client::upstox;

const TIMEOUT: Duration = Duration::from_secs(10);

// ---------- offline unit-level tests ----------

#[test]
fn mode_names_round_trip() {
    for mode in Mode::ALL {
        assert_eq!(mode.as_str().parse::<Mode>().unwrap(), mode);
    }
    assert_eq!(Mode::OptionGreeks.to_string(), "option_greeks");
    assert_eq!(Mode::FullD30.as_str(), "full_d30");
    let err = "d5".parse::<Mode>().unwrap_err();
    assert!(matches!(err, FeederError::InvalidMode(_)));
    assert_eq!(err.to_string(), "Invalid mode provided d5");
}

#[test]
fn request_frame_has_python_shape() {
    let json = build_request(RequestMethod::Sub, &["NSE_INDEX|Nifty 50", "NSE_INDEX|Nifty Bank"], Some(Mode::Full));
    // Field order matches Python's json.dumps of the request dict
    assert!(json.starts_with("{\"guid\":\""), "{json}");
    assert!(json.contains("\"method\":\"sub\",\"data\":{\"instrumentKeys\":[\"NSE_INDEX|Nifty 50\",\"NSE_INDEX|Nifty Bank\"],\"mode\":\"full\"}}"), "{json}");

    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    let guid = value["guid"].as_str().unwrap();
    assert_eq!(guid.len(), 36);
    assert_eq!(guid.as_bytes()[14], b'4');
    assert_eq!(guid.matches('-').count(), 4);

    let unsub: serde_json::Value = serde_json::from_str(&build_request(RequestMethod::Unsub, &["A"], None)).unwrap();
    assert_eq!(unsub["method"], "unsub");
    assert!(unsub["data"].get("mode").is_none());
    assert_eq!(unsub["data"]["instrumentKeys"], serde_json::json!(["A"]));

    let change: serde_json::Value =
        serde_json::from_str(&build_request(RequestMethod::ChangeMode, &["A"], Some(Mode::OptionGreeks))).unwrap();
    assert_eq!(change["method"], "change_mode");
    assert_eq!(change["data"]["mode"], "option_greeks");
    assert_ne!(change["guid"], unsub["guid"]);
}

fn sample_feed() -> FeedResponse {
    let ltpc = Ltpc { ltp: 24_500.25, ltt: 1_733_000_000_000, ltq: 75, cp: 24_400.0, iep: Some(24_450.5), cts_vwap: Some(24_480.75) };
    let mut feeds = HashMap::new();
    feeds.insert("NSE_INDEX|Nifty 50".to_owned(), Feed { feed_union: Some(feed::FeedUnion::Ltpc(ltpc)), request_mode: 0 });
    let expiring = StatusInfo { status: "INDEX_EXPIRY_CLOSE".to_owned(), updated_time: 1_733_000_000_000 };
    let market_info = MarketInfo { expiring_index_status: HashMap::from([("NSE_FO".to_owned(), expiring)]), ..Default::default() };
    FeedResponse { r#type: Type::LiveFeed as i32, feeds, current_ts: 1_733_000_000_123, market_info: Some(market_info) }
}

#[test]
fn decodes_feed_response() {
    let bytes = sample_feed().encode_to_vec();
    let decoded = decode_feed(&bytes).unwrap();
    assert_eq!(decoded, sample_feed());
    assert_eq!(decoded.r#type(), Type::LiveFeed);
    match &decoded.feeds["NSE_INDEX|Nifty 50"].feed_union {
        Some(feed::FeedUnion::Ltpc(ltpc)) => {
            assert_eq!(ltpc.ltp, 24_500.25);
            assert_eq!(ltpc.iep, Some(24_450.5));
            assert_eq!(ltpc.cts_vwap, Some(24_480.75));
        }
        other => panic!("unexpected feed {other:?}"),
    }
    let market_info = decoded.market_info.as_ref().unwrap();
    assert_eq!(market_info.expiring_index_status["NSE_FO"].status, "INDEX_EXPIRY_CLOSE");
    assert!(matches!(decode_feed(&[0xff, 0xff, 0xff]), Err(FeederError::Decode(_))));
}

#[test]
fn tracks_subscriptions_offline() {
    let streamer = MarketDataStreamerV3::new(upstox::client("t"), ["A", "B", "A"], Mode::Full);
    assert_eq!(streamer.subscriptions(), BTreeMap::from([(Mode::Full, vec!["A".to_owned(), "B".to_owned()])]));
    assert!(!streamer.is_connected());

    // Not connected: nothing is sent and tracking is unchanged
    assert!(matches!(streamer.subscribe(["C"], Mode::Ltpc), Err(FeederError::NotConnected)));
    assert!(matches!(streamer.unsubscribe(["A"]), Err(FeederError::NotConnected)));
    assert!(matches!(streamer.change_mode(["A"], Mode::Ltpc), Err(FeederError::NotConnected)));
    assert_eq!(streamer.subscriptions().len(), 1);

    // Clones share the same state
    streamer.clone().clear_subscriptions();
    assert!(streamer.subscriptions().is_empty());

    let empty = MarketDataStreamerV3::new(upstox::client("t"), Vec::<String>::new(), Mode::Ltpc);
    assert!(empty.subscriptions().is_empty());
}

#[test]
fn portfolio_update_types() {
    let p = |o, p, h, g| PortfolioDataStreamer::new(upstox::client("t"), o, p, h, g).update_types().map(str::to_owned);
    assert_eq!(p(true, false, false, false).as_deref(), Some("order"));
    assert_eq!(p(true, true, false, false).as_deref(), Some("order,position"));
    assert_eq!(p(true, true, true, true).as_deref(), Some("order,holding,position,gtt_order"));
    assert_eq!(p(false, true, false, true).as_deref(), Some("position,gtt_order"));
    assert_eq!(p(false, false, false, false), None);
}

#[test]
fn disabling_auto_reconnect_notifies() {
    let streamer = PortfolioDataStreamer::new(upstox::client("t"), true, false, false, false);
    let events = Events::default();
    events.attach_portfolio(&streamer);
    streamer.auto_reconnect(false, Duration::ZERO, 0);
    assert_eq!(events.all(), vec!["stopped:Disabled by client.".to_owned()]);
}

// ---------- loopback mock server ----------

type ServerWs = WebSocketStream<TcpStream>;

/// Authorize endpoint plus feed socket on 127.0.0.1; accepted sockets are handed to the test.
struct MockServer {
    http_port: u16,
    auth_requests: Arc<Mutex<Vec<String>>>,
    auth_headers: Arc<Mutex<Vec<String>>>,
    ws_headers: Arc<Mutex<Vec<String>>>,
    // Statuses for the next authorize calls; 200 once empty
    auth_statuses: Arc<Mutex<VecDeque<u16>>>,
    sockets: mpsc::UnboundedReceiver<ServerWs>,
}

impl MockServer {
    // The handshake callback's error type is fixed by tungstenite
    #[allow(clippy::result_large_err)]
    async fn start() -> MockServer {
        let http = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let ws = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let http_port = http.local_addr().unwrap().port();
        let ws_port = ws.local_addr().unwrap().port();
        let auth_requests = Arc::new(Mutex::new(Vec::new()));
        let auth_headers = Arc::new(Mutex::new(Vec::new()));
        let ws_headers = Arc::new(Mutex::new(Vec::new()));
        let auth_statuses = Arc::new(Mutex::new(VecDeque::new()));
        let (tx, sockets) = mpsc::unbounded_channel();

        let (requests, headers, statuses) = (auth_requests.clone(), auth_headers.clone(), auth_statuses.clone());
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = http.accept().await {
                let (requests, headers, statuses) = (requests.clone(), headers.clone(), statuses.clone());
                tokio::spawn(async move {
                    let request = read_http_request(&mut stream).await;
                    requests.lock().unwrap().push(request.lines().next().unwrap_or_default().to_owned());
                    headers.lock().unwrap().push(header(&request, "authorization"));
                    let status = statuses.lock().unwrap().pop_front().unwrap_or(200);
                    let body = if status == 200 {
                        format!("{{\"status\":\"success\",\"data\":{{\"authorized_redirect_uri\":\"ws://127.0.0.1:{ws_port}/feed?code=x\"}}}}")
                    } else {
                        "{\"status\":\"error\",\"errors\":[{\"errorCode\":\"UDAPI100050\",\"message\":\"Invalid token\"}]}".to_owned()
                    };
                    let response = format!(
                        "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = stream.write_all(response.as_bytes()).await;
                    let _ = stream.shutdown().await;
                });
            }
        });

        let ws_headers_task = ws_headers.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = ws.accept().await {
                let ws_headers = ws_headers_task.clone();
                let callback = move |request: &Request, response: Response| {
                    let auth = request.headers().get("authorization").and_then(|v| v.to_str().ok()).unwrap_or_default();
                    ws_headers.lock().unwrap().push(format!("{} {}", request.uri(), auth));
                    Ok(response)
                };
                if let Ok(socket) = tokio_tungstenite::accept_hdr_async(stream, callback).await {
                    let _ = tx.send(socket);
                }
            }
        });

        MockServer { http_port, auth_requests, auth_headers, ws_headers, auth_statuses, sockets }
    }

    fn config(&self) -> upstox_client::apis::configuration::Configuration {
        let mut config = upstox::client("test-token");
        config.base_path = format!("http://127.0.0.1:{}", self.http_port);
        config
    }

    fn fail_authorize(&self, statuses: &[u16]) {
        self.auth_statuses.lock().unwrap().extend(statuses);
    }

    async fn accept(&mut self) -> ServerWs {
        tokio::time::timeout(TIMEOUT, self.sockets.recv()).await.expect("no websocket connection").unwrap()
    }
}

async fn read_http_request(stream: &mut TcpStream) -> String {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
        match stream.read(&mut chunk).await {
            Ok(0) | Err(_) => break,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
        }
    }
    String::from_utf8_lossy(&buf).into_owned()
}

fn header(request: &str, name: &str) -> String {
    request
        .lines()
        .filter_map(|l| l.split_once(':'))
        .find(|(k, _)| k.trim().eq_ignore_ascii_case(name))
        .map(|(_, v)| v.trim().to_owned())
        .unwrap_or_default()
}

/// Next data frame from the client, parsed as a request.
async fn next_request(ws: &mut ServerWs) -> serde_json::Value {
    loop {
        let frame = tokio::time::timeout(TIMEOUT, ws.next()).await.expect("no frame").unwrap().unwrap();
        match frame {
            Message::Binary(bytes) => return serde_json::from_slice(&bytes).unwrap(),
            Message::Text(text) => panic!("expected a binary frame, got text {text}"),
            _ => continue,
        }
    }
}

/// Waits for the client's close frame and returns its code.
async fn next_close(ws: &mut ServerWs) -> Option<u16> {
    loop {
        match tokio::time::timeout(TIMEOUT, ws.next()).await.expect("no close") {
            Some(Ok(Message::Close(frame))) => return frame.map(|f| u16::from(f.code)),
            Some(Ok(_)) => continue,
            _ => return None,
        }
    }
}

/// Lifecycle events recorded as strings, e.g. "open", "close:1000:".
#[derive(Clone, Default)]
struct Events(Arc<Mutex<Vec<String>>>);

impl Events {
    fn push(&self, e: String) {
        self.0.lock().unwrap().push(e);
    }

    fn all(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }

    fn count(&self, prefix: &str) -> usize {
        self.all().iter().filter(|e| e.starts_with(prefix)).count()
    }

    async fn wait_for(&self, prefix: &str, n: usize) {
        let deadline = tokio::time::Instant::now() + TIMEOUT;
        while self.count(prefix) < n {
            assert!(tokio::time::Instant::now() < deadline, "timed out waiting for {n} x {prefix}: {:?}", self.all());
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    fn attach_market(&self, s: &MarketDataStreamerV3) {
        let (a, b, c, d, e) = (self.clone(), self.clone(), self.clone(), self.clone(), self.clone());
        s.on_open(move || a.push("open".into()))
            .on_close(move |code, reason| b.push(format!("close:{code}:{reason}")))
            .on_error(move |err| c.push(format!("error:{err}")))
            .on_reconnecting(move |msg| d.push(format!("reconnecting:{msg}")))
            .on_auto_reconnect_stopped(move |msg| e.push(format!("stopped:{msg}")));
    }

    fn attach_portfolio(&self, s: &PortfolioDataStreamer) {
        let (a, b, c, d, e) = (self.clone(), self.clone(), self.clone(), self.clone(), self.clone());
        s.on_open(move || a.push("open".into()))
            .on_close(move |code, reason| b.push(format!("close:{code}:{reason}")))
            .on_error(move |err| c.push(format!("error:{err}")))
            .on_reconnecting(move |msg| d.push(format!("reconnecting:{msg}")))
            .on_auto_reconnect_stopped(move |msg| e.push(format!("stopped:{msg}")));
    }
}

#[tokio::test]
async fn market_connect_subscribe_message_reconnect() {
    let mut server = MockServer::start().await;
    let streamer = MarketDataStreamerV3::new(server.config(), ["NSE_INDEX|Nifty 50"], Mode::Full);
    let events = Events::default();
    events.attach_market(&streamer);
    let (feeds_tx, mut feeds) = mpsc::unbounded_channel();
    streamer.on_message(move |feed| {
        let _ = feeds_tx.send(feed.clone());
    });
    streamer.auto_reconnect(true, Duration::from_millis(50), 3);

    streamer.connect().await.unwrap();
    assert!(streamer.is_connected());
    let mut ws = server.accept().await;
    assert_eq!(server.auth_requests.lock().unwrap()[0], "GET /v3/feed/market-data-feed/authorize HTTP/1.1");
    assert_eq!(server.auth_headers.lock().unwrap()[0], "Bearer test-token");
    assert_eq!(server.ws_headers.lock().unwrap()[0], "/feed?code=x Bearer test-token");

    // Initial keys are subscribed on open
    let first = next_request(&mut ws).await;
    assert_eq!(first["method"], "sub");
    assert_eq!(first["data"]["mode"], "full");
    assert_eq!(first["data"]["instrumentKeys"], serde_json::json!(["NSE_INDEX|Nifty 50"]));
    events.wait_for("open", 1).await;

    streamer.subscribe(["NSE_INDEX|Nifty Bank"], Mode::Ltpc).unwrap();
    let sub = next_request(&mut ws).await;
    assert_eq!(sub["data"]["mode"], "ltpc");
    assert_eq!(sub["data"]["instrumentKeys"], serde_json::json!(["NSE_INDEX|Nifty Bank"]));

    ws.send(Message::binary(sample_feed().encode_to_vec())).await.unwrap();
    let feed = tokio::time::timeout(TIMEOUT, feeds.recv()).await.unwrap().unwrap();
    assert_eq!(feed, sample_feed());

    // Garbage is reported through on_error, not delivered
    ws.send(Message::binary(vec![0xffu8, 0xff, 0xff])).await.unwrap();
    events.wait_for("error:Failed to decode", 1).await;

    // Drop the socket without a close frame: the client reconnects and replays both modes
    drop(ws);
    events.wait_for("reconnecting:Auto reconnect attempt 1/3", 1).await;
    let mut ws = server.accept().await;
    let replay = [next_request(&mut ws).await, next_request(&mut ws).await];
    assert_eq!(replay[0]["data"]["mode"], "ltpc");
    assert_eq!(replay[0]["data"]["instrumentKeys"], serde_json::json!(["NSE_INDEX|Nifty Bank"]));
    assert_eq!(replay[1]["data"]["mode"], "full");
    assert_eq!(replay[1]["data"]["instrumentKeys"], serde_json::json!(["NSE_INDEX|Nifty 50"]));
    events.wait_for("open", 2).await;
    assert_eq!(server.auth_requests.lock().unwrap().len(), 2);
    assert!(events.all().iter().any(|e| e.starts_with("close:1006:")), "{:?}", events.all());

    streamer.change_mode(["NSE_INDEX|Nifty Bank"], Mode::Full).unwrap();
    assert_eq!(next_request(&mut ws).await["method"], "change_mode");
    streamer.unsubscribe(["NSE_INDEX|Nifty 50"]).unwrap();
    let unsub = next_request(&mut ws).await;
    assert_eq!(unsub["method"], "unsub");
    assert!(unsub["data"].get("mode").is_none());
    assert_eq!(streamer.subscriptions(), BTreeMap::from([(Mode::Full, vec!["NSE_INDEX|Nifty Bank".to_owned()])]));

    // Disconnect sends close 1000 and does not reconnect
    let (_, code) = tokio::join!(streamer.disconnect(), next_close(&mut ws));
    assert_eq!(code, Some(1000));
    assert!(!streamer.is_connected());
    assert_eq!(events.all().last().unwrap(), "close:1000:");
    assert_eq!(events.count("reconnecting"), 1);
    assert!(matches!(streamer.subscribe(["X"], Mode::Ltpc), Err(FeederError::NotConnected)));
}

#[tokio::test]
async fn reconnect_stops_after_retry_count() {
    let mut server = MockServer::start().await;
    let streamer = MarketDataStreamerV3::new(server.config(), ["NSE_INDEX|Nifty 50"], Mode::Ltpc);
    let events = Events::default();
    events.attach_market(&streamer);
    streamer.auto_reconnect(true, Duration::from_millis(20), 2);

    streamer.connect().await.unwrap();
    let mut ws = server.accept().await;
    next_request(&mut ws).await;
    server.fail_authorize(&[500, 500]);
    ws.close(Some(CloseFrame { code: CloseCode::Error, reason: "going away".into() })).await.unwrap();

    events.wait_for("stopped:", 1).await;
    let all = events.all();
    assert!(all.contains(&"close:1011:going away".to_owned()), "{all:?}");
    assert_eq!(events.count("reconnecting:Auto reconnect attempt 1/2"), 1);
    assert_eq!(events.count("reconnecting:Auto reconnect attempt 2/2"), 1);
    assert_eq!(events.count("error:WebSocket authorization failed (HTTP 500)"), 2);
    assert_eq!(all.last().unwrap(), "stopped:retryCount of 2 exhausted.");
    // Failed reconnect attempts do not report close, as in streamer.py
    assert_eq!(events.count("close:"), 1);
    streamer.disconnect().await;
}

#[tokio::test]
async fn unauthorized_connect_fails_without_retry() {
    let server = MockServer::start().await;
    server.fail_authorize(&[401]);
    let streamer = MarketDataStreamerV3::new(server.config(), ["NSE_INDEX|Nifty 50"], Mode::Full);
    let events = Events::default();
    events.attach_market(&streamer);

    let err = streamer.connect().await.unwrap_err();
    assert!(err.is_unauthorized(), "{err}");
    assert_eq!(events.count("error:WebSocket authorization failed (HTTP 401 Unauthorized)"), 1);
    assert_eq!(events.count("reconnecting"), 0);
    assert!(!streamer.is_connected());
}

#[tokio::test]
async fn unauthorized_reconnect_stops() {
    let mut server = MockServer::start().await;
    let streamer = MarketDataStreamerV3::new(server.config(), Vec::<String>::new(), Mode::Full);
    let events = Events::default();
    events.attach_market(&streamer);
    streamer.auto_reconnect(true, Duration::from_millis(20), 5);

    streamer.connect().await.unwrap();
    let ws = server.accept().await;
    server.fail_authorize(&[401]);
    drop(ws);

    events.wait_for("stopped:", 1).await;
    assert_eq!(events.count("reconnecting"), 1);
    assert_eq!(events.all().last().unwrap(), "stopped:Access token rejected (HTTP 401).");
    streamer.disconnect().await;
}

#[tokio::test]
async fn portfolio_text_messages_and_normal_close() {
    let mut server = MockServer::start().await;
    let streamer = PortfolioDataStreamer::new(server.config(), true, true, false, false);
    let events = Events::default();
    events.attach_portfolio(&streamer);
    let (tx, mut messages) = mpsc::unbounded_channel();
    streamer.on_message(move |message| {
        let _ = tx.send(message.to_owned());
    });

    streamer.connect().await.unwrap();
    let mut ws = server.accept().await;
    assert_eq!(
        server.auth_requests.lock().unwrap()[0],
        "GET /v2/feed/portfolio-stream-feed/authorize?update_types=order%2Cposition HTTP/1.1"
    );

    let update = r#"{"update_type":"order","order_id":"1"}"#;
    ws.send(Message::text(update)).await.unwrap();
    assert_eq!(tokio::time::timeout(TIMEOUT, messages.recv()).await.unwrap().unwrap(), update);

    // A server close with 1000 is final
    ws.close(Some(CloseFrame { code: CloseCode::Normal, reason: "bye".into() })).await.unwrap();
    events.wait_for("close:1000:bye", 1).await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(events.count("reconnecting"), 0);
    assert_eq!(server.auth_requests.lock().unwrap().len(), 1);
    streamer.disconnect().await;
}
