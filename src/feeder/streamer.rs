//! Connection core shared by the streamers: authorize, connect, read on a tokio task and auto-reconnect.

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpStream;
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::header::{AUTHORIZATION, USER_AGENT};
use tokio_tungstenite::tungstenite::http::{HeaderValue, StatusCode};
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::{self, Message};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use super::market_data_streamer_v3::Subscriptions;
use crate::apis::configuration::Configuration;
use crate::apis::{self, websocket_api};
use crate::upstox::SDK_VERSION;

type Ws = WebSocketStream<MaybeTlsStream<TcpStream>>;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
const CLOSE_TIMEOUT: Duration = Duration::from_secs(2);
const CLOSE_NORMAL: u16 = 1000;
const CLOSE_NO_STATUS: u16 = 1005;
const CLOSE_ABNORMAL: u16 = 1006;

/// Errors returned by the streamers and passed to `on_error`.
#[derive(Debug)]
#[non_exhaustive]
pub enum FeederError {
    /// The WebSocket is not open, so the request was not sent.
    NotConnected,
    /// The mode name is not one of `ltpc`, `full`, `option_greeks` or `full_d30`.
    InvalidMode(String),
    /// The access token was rejected (HTTP 401); auto-reconnect does not retry this.
    Unauthorized(String),
    /// The authorize call failed or returned no redirect URI.
    Authorize(String),
    /// The WebSocket handshake or transport failed.
    WebSocket(tungstenite::Error),
    /// A market data message could not be decoded.
    Decode(prost::DecodeError),
}

impl FeederError {
    /// Whether the server rejected the access token.
    pub fn is_unauthorized(&self) -> bool {
        matches!(self, FeederError::Unauthorized(_))
    }
}

impl fmt::Display for FeederError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FeederError::NotConnected => f.write_str("WebSocket is not open."),
            FeederError::InvalidMode(mode) => write!(f, "Invalid mode provided {mode}"),
            FeederError::Unauthorized(msg) | FeederError::Authorize(msg) => f.write_str(msg),
            FeederError::WebSocket(e) => write!(f, "WebSocket error: {e}"),
            FeederError::Decode(e) => write!(f, "Failed to decode market data feed message: {e}"),
        }
    }
}

impl std::error::Error for FeederError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FeederError::WebSocket(e) => Some(e),
            FeederError::Decode(e) => Some(e),
            _ => None,
        }
    }
}

type Listener<F> = Option<Arc<F>>;
type CloseFn = dyn Fn(u16, &str) + Send + Sync;
type ErrorFn = dyn Fn(&FeederError) + Send + Sync;
type TextFn = dyn Fn(&str) + Send + Sync;

/// Registered event listeners; each is optional.
pub(crate) struct Callbacks<M> {
    pub open: Listener<dyn Fn() + Send + Sync>,
    pub close: Listener<CloseFn>,
    pub error: Listener<ErrorFn>,
    pub reconnecting: Listener<TextFn>,
    pub auto_reconnect_stopped: Listener<TextFn>,
    pub message: Listener<dyn Fn(&M) + Send + Sync>,
}

impl<M> Default for Callbacks<M> {
    fn default() -> Self {
        Callbacks { open: None, close: None, error: None, reconnecting: None, auto_reconnect_stopped: None, message: None }
    }
}

/// Which feed to authorize against.
pub(crate) enum Endpoint {
    MarketDataV3,
    Portfolio(Option<String>),
}

/// Connection state guarded by one lock, so subscription changes and the replay on open cannot interleave.
pub(crate) struct State {
    sender: Option<mpsc::UnboundedSender<Message>>,
    pub subscriptions: Subscriptions,
    enable_auto_reconnect: bool,
    interval: Duration,
    retry_count: u32,
}

impl State {
    /// Queues a frame on the open connection.
    pub fn send(&self, frame: Message) -> Result<(), FeederError> {
        match &self.sender {
            Some(tx) => tx.send(frame).map_err(|_| FeederError::NotConnected),
            None => Err(FeederError::NotConnected),
        }
    }
}

/// Shared by a streamer's handles and its background task.
pub(crate) struct Core<M> {
    config: Configuration,
    endpoint: Endpoint,
    decode: fn(Message) -> Option<Result<M, FeederError>>,
    callbacks: Mutex<Callbacks<M>>,
    state: Mutex<State>,
    stop: watch::Sender<bool>,
    task: Mutex<Option<JoinHandle<()>>>,
}

impl<M: Send + 'static> Core<M> {
    pub fn new(config: Configuration, endpoint: Endpoint, subscriptions: Subscriptions,
               decode: fn(Message) -> Option<Result<M, FeederError>>) -> Arc<Self> {
        Arc::new(Core {
            config,
            endpoint,
            decode,
            callbacks: Mutex::new(Callbacks::default()),
            state: Mutex::new(State {
                sender: None,
                subscriptions,
                enable_auto_reconnect: true,
                interval: Duration::from_secs(1),
                retry_count: 5,
            }),
            stop: watch::channel(false).0,
            task: Mutex::new(None),
        })
    }

    pub fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn callbacks(&self) -> MutexGuard<'_, Callbacks<M>> {
        self.callbacks.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn is_connected(&self) -> bool {
        self.state().sender.is_some()
    }

    /// Authorizes and opens the socket, then hands it to a background task; a no-op while already running.
    pub async fn connect(self: &Arc<Self>) -> Result<(), FeederError> {
        if self.task.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|t| !t.is_finished()) {
            return Ok(());
        }
        self.stop.send_replace(false);
        let ws = match self.open().await {
            Ok(ws) => ws,
            Err(e) => {
                self.emit_error(&e);
                return Err(e);
            }
        };
        let rx = self.install();
        let stop = self.stop.subscribe();
        let handle = tokio::spawn(Arc::clone(self).run(ws, rx, stop));
        *self.task.lock().unwrap_or_else(|e| e.into_inner()) = Some(handle);
        Ok(())
    }

    /// Closes the connection without reconnecting and waits for the background task to end.
    pub async fn disconnect(&self) {
        self.stop.send_replace(true);
        let handle = self.task.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(handle) = handle {
            let _ = handle.await;
        }
    }

    pub fn auto_reconnect(&self, enable: bool, interval: Duration, retry_count: u32) {
        {
            let mut state = self.state();
            state.enable_auto_reconnect = enable;
            state.interval = interval;
            state.retry_count = retry_count;
        }
        if !enable {
            self.emit_stopped("Disabled by client.");
        }
    }

    async fn authorize(&self) -> Result<String, FeederError> {
        let response = match &self.endpoint {
            Endpoint::MarketDataV3 => {
                websocket_api::get_market_data_feed_authorize_v3(&self.config).await.map_err(authorize_error)?
            }
            Endpoint::Portfolio(update_types) => {
                websocket_api::get_portfolio_stream_feed_authorize(&self.config, update_types.as_deref())
                    .await
                    .map_err(authorize_error)?
            }
        };
        response
            .data
            .and_then(|d| d.authorized_redirect_uri)
            .ok_or_else(|| FeederError::Authorize("WebSocket authorization returned no authorized_redirect_uri".into()))
    }

    async fn open(&self) -> Result<Ws, FeederError> {
        let url = self.authorize().await?;
        let mut request = url.as_str().into_client_request().map_err(FeederError::WebSocket)?;
        let headers = request.headers_mut();
        if let Some(token) = &self.config.oauth_access_token {
            let value = HeaderValue::from_str(&format!("Bearer {token}"))
                .map_err(|e| FeederError::Authorize(format!("Invalid access token: {e}")))?;
            headers.insert(AUTHORIZATION, value);
        }
        if let Some(agent) = self.config.user_agent.as_deref().and_then(|a| HeaderValue::from_str(a).ok()) {
            headers.insert(USER_AGENT, agent);
        }
        headers.insert("X-Upstox-SDK-Language", HeaderValue::from_static("rust"));
        headers.insert("X-Upstox-SDK-Version", HeaderValue::from_static(SDK_VERSION));

        match tokio::time::timeout(CONNECT_TIMEOUT, tokio_tungstenite::connect_async(request)).await {
            Ok(Ok((ws, _))) => Ok(ws),
            Ok(Err(tungstenite::Error::Http(response))) if response.status() == StatusCode::UNAUTHORIZED => {
                Err(FeederError::Unauthorized("WebSocket connect failed (HTTP 401 Unauthorized)".into()))
            }
            Ok(Err(e)) => Err(FeederError::WebSocket(e)),
            Err(_) => Err(FeederError::WebSocket(tungstenite::Error::Io(std::io::ErrorKind::TimedOut.into()))),
        }
    }

    /// Opens a send channel for the new connection, queuing the tracked subscriptions first.
    fn install(&self) -> mpsc::UnboundedReceiver<Message> {
        let (tx, rx) = mpsc::unbounded_channel();
        let mut state = self.state();
        for frame in state.subscriptions.replay_frames() {
            let _ = tx.send(frame);
        }
        state.sender = Some(tx);
        rx
    }

    async fn run(self: Arc<Self>, ws: Ws, rx: mpsc::UnboundedReceiver<Message>, mut stop: watch::Receiver<bool>) {
        let mut connection = Some((ws, rx));
        while let Some((ws, rx)) = connection.take() {
            self.emit_open();
            let (code, reason) = self.read_loop(ws, rx, &mut stop).await;
            self.state().sender = None;
            let stopped = *stop.borrow();
            self.emit_close(if stopped { CLOSE_NORMAL } else { code }, &reason);
            if stopped || code == CLOSE_NORMAL || !self.state().enable_auto_reconnect {
                break;
            }
            connection = self.reconnect(&mut stop).await;
        }
    }

    /// Pumps frames both ways until the socket closes; returns the close code and reason.
    async fn read_loop(&self, mut ws: Ws, mut rx: mpsc::UnboundedReceiver<Message>,
                       stop: &mut watch::Receiver<bool>) -> (u16, String) {
        loop {
            tokio::select! {
                _ = stopped(stop) => {
                    let frame = CloseFrame { code: CloseCode::Normal, reason: "".into() };
                    let _ = ws.close(Some(frame)).await;
                    // Wait briefly for the server's close reply so the shutdown is clean
                    let _ = tokio::time::timeout(CLOSE_TIMEOUT, async { while ws.next().await.is_some() {} }).await;
                    return (CLOSE_NORMAL, String::new());
                }
                Some(frame) = rx.recv() => {
                    if let Err(e) = ws.send(frame).await {
                        let reason = e.to_string();
                        self.emit_error(&FeederError::WebSocket(e));
                        return (CLOSE_ABNORMAL, reason);
                    }
                }
                frame = ws.next() => match frame {
                    Some(Ok(Message::Close(frame))) => {
                        // Flush the close reply tungstenite queued
                        let _ = ws.close(None).await;
                        return frame.map_or((CLOSE_NO_STATUS, String::new()), |f| (u16::from(f.code), f.reason.to_string()));
                    }
                    Some(Ok(frame)) => self.dispatch(frame),
                    Some(Err(e)) => {
                        let reason = e.to_string();
                        self.emit_error(&FeederError::WebSocket(e));
                        return (CLOSE_ABNORMAL, reason);
                    }
                    None => return (CLOSE_ABNORMAL, "connection closed".into()),
                },
            }
        }
    }

    /// Retries the connection like streamer.py: first attempt at once, then every interval, retry_count times.
    async fn reconnect(&self, stop: &mut watch::Receiver<bool>)
                       -> Option<(Ws, mpsc::UnboundedReceiver<Message>)> {
        let mut attempt = 0;
        loop {
            let (enable, interval, retry_count) = {
                let state = self.state();
                (state.enable_auto_reconnect, state.interval, state.retry_count)
            };
            if !enable {
                return None;
            }
            if attempt >= retry_count {
                self.emit_stopped(&format!("retryCount of {retry_count} exhausted."));
                return None;
            }
            if attempt > 0 {
                tokio::select! {
                    _ = stopped(stop) => return None,
                    _ = tokio::time::sleep(interval) => {}
                }
            }
            attempt += 1;
            self.emit_reconnecting(&format!("Auto reconnect attempt {attempt}/{retry_count}"));
            let result = tokio::select! {
                _ = stopped(stop) => return None,
                result = self.open() => result,
            };
            match result {
                Ok(ws) => return Some((ws, self.install())),
                Err(e) => {
                    self.emit_error(&e);
                    if e.is_unauthorized() {
                        self.emit_stopped("Access token rejected (HTTP 401).");
                        return None;
                    }
                }
            }
        }
    }

    fn dispatch(&self, frame: Message) {
        match (self.decode)(frame) {
            Some(Ok(message)) => {
                let callback = self.callbacks().message.clone();
                if let Some(callback) = callback {
                    callback(&message);
                }
            }
            Some(Err(e)) => self.emit_error(&e),
            None => {}
        }
    }

    // Each emit clones the listener out of the lock so callbacks may call back into the streamer.
    fn emit_open(&self) {
        let callback = self.callbacks().open.clone();
        if let Some(callback) = callback {
            callback();
        }
    }

    fn emit_close(&self, code: u16, reason: &str) {
        let callback = self.callbacks().close.clone();
        if let Some(callback) = callback {
            callback(code, reason);
        }
    }

    pub fn emit_error(&self, error: &FeederError) {
        let callback = self.callbacks().error.clone();
        if let Some(callback) = callback {
            callback(error);
        }
    }

    fn emit_reconnecting(&self, message: &str) {
        let callback = self.callbacks().reconnecting.clone();
        if let Some(callback) = callback {
            callback(message);
        }
    }

    fn emit_stopped(&self, message: &str) {
        let callback = self.callbacks().auto_reconnect_stopped.clone();
        if let Some(callback) = callback {
            callback(message);
        }
    }
}

/// Resolves once disconnect was requested; the watch guard is dropped before returning.
async fn stopped(stop: &mut watch::Receiver<bool>) {
    let _ = stop.wait_for(|s| *s).await;
}

fn authorize_error<T>(error: apis::Error<T>) -> FeederError {
    match &error {
        apis::Error::ResponseError(r) if r.status == reqwest::StatusCode::UNAUTHORIZED => {
            FeederError::Unauthorized(format!("WebSocket authorization failed (HTTP 401 Unauthorized): {}", r.content))
        }
        apis::Error::ResponseError(r) => {
            FeederError::Authorize(format!("WebSocket authorization failed (HTTP {}): {}", r.status.as_u16(), r.content))
        }
        _ => FeederError::Authorize(format!("WebSocket authorization failed: {error}")),
    }
}

/// Adds the lifecycle setters and connection methods shared by both streamers.
macro_rules! streamer_methods {
    () => {
        /// Authorizes with the access token and connects; the socket is then served by a background tokio task.
        /// Errors are also passed to `on_error`. Calling it while connected does nothing.
        pub async fn connect(&self) -> Result<(), FeederError> {
            self.core.connect().await
        }

        /// Closes the connection with code 1000, without reconnecting, and waits for the background task.
        pub async fn disconnect(&self) {
            self.core.disconnect().await
        }

        /// Configures reconnecting after an abnormal close (default: enabled, 1 second, 5 retries).
        pub fn auto_reconnect(&self, enable: bool, interval: std::time::Duration, retry_count: u32) {
            self.core.auto_reconnect(enable, interval, retry_count)
        }

        /// Whether the WebSocket is currently open.
        pub fn is_connected(&self) -> bool {
            self.core.is_connected()
        }

        /// Called when the connection opens, including after each reconnect.
        pub fn on_open(&self, f: impl Fn() + Send + Sync + 'static) -> &Self {
            self.core.callbacks().open = Some(std::sync::Arc::new(f));
            self
        }

        /// Called with the close code and reason when the connection closes.
        pub fn on_close(&self, f: impl Fn(u16, &str) + Send + Sync + 'static) -> &Self {
            self.core.callbacks().close = Some(std::sync::Arc::new(f));
            self
        }

        /// Called on connection, transport and decode errors.
        pub fn on_error(&self, f: impl Fn(&FeederError) + Send + Sync + 'static) -> &Self {
            self.core.callbacks().error = Some(std::sync::Arc::new(f));
            self
        }

        /// Called before each reconnect attempt, e.g. "Auto reconnect attempt 1/5".
        pub fn on_reconnecting(&self, f: impl Fn(&str) + Send + Sync + 'static) -> &Self {
            self.core.callbacks().reconnecting = Some(std::sync::Arc::new(f));
            self
        }

        /// Called when auto-reconnect gives up: retries exhausted, disabled by the client, or the token was rejected.
        pub fn on_auto_reconnect_stopped(&self, f: impl Fn(&str) + Send + Sync + 'static) -> &Self {
            self.core.callbacks().auto_reconnect_stopped = Some(std::sync::Arc::new(f));
            self
        }
    };
}

pub(crate) use streamer_methods;
