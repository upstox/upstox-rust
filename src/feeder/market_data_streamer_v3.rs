//! V3 market data streamer: tracks subscriptions per mode and decodes protobuf feed messages.

use std::collections::hash_map::RandomState;
use std::collections::BTreeMap;
use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use prost::Message as _;
use serde::Serialize;
use tokio_tungstenite::tungstenite::Message;

use super::proto::FeedResponse;
use super::streamer::{streamer_methods, Core, Endpoint};
use super::{FeederError, Mode};
use crate::apis::configuration::Configuration;

/// Method of a subscription request frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestMethod {
    /// `sub`: subscribe keys in a mode.
    Sub,
    /// `change_mode`: move subscribed keys to another mode.
    ChangeMode,
    /// `unsub`: stop updates for keys.
    Unsub,
}

impl RequestMethod {
    /// The wire name: `sub`, `change_mode` or `unsub`.
    pub fn as_str(self) -> &'static str {
        match self {
            RequestMethod::Sub => "sub",
            RequestMethod::ChangeMode => "change_mode",
            RequestMethod::Unsub => "unsub",
        }
    }
}

#[derive(Serialize)]
struct Request<'a> {
    guid: String,
    method: &'a str,
    data: RequestData<'a>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RequestData<'a> {
    instrument_keys: Vec<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mode: Option<&'a str>,
}

/// Builds the JSON request the feed expects, `{"guid","method","data":{"instrumentKeys","mode"}}`; sent as a binary frame.
pub fn build_request<S: AsRef<str>>(method: RequestMethod, instrument_keys: &[S], mode: Option<Mode>) -> String {
    let request = Request {
        guid: new_guid(),
        method: method.as_str(),
        data: RequestData {
            instrument_keys: instrument_keys.iter().map(AsRef::as_ref).collect(),
            mode: mode.map(Mode::as_str),
        },
    };
    serde_json::to_string(&request).expect("request serializes")
}

/// Decodes one binary feed message.
pub fn decode_feed(bytes: &[u8]) -> Result<FeedResponse, FeederError> {
    FeedResponse::decode(bytes).map_err(FeederError::Decode)
}

/// Returns a random version 4 UUID string, like Python's `uuid.uuid4()`.
fn new_guid() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let mut first = RandomState::new().build_hasher();
    first.write_u64(COUNTER.fetch_add(1, Ordering::Relaxed));
    first.write_u128(nanos);
    let high = first.finish();
    let mut second = RandomState::new().build_hasher();
    second.write_u64(high);
    let mut b = [0u8; 16];
    b[..8].copy_from_slice(&high.to_be_bytes());
    b[8..].copy_from_slice(&second.finish().to_be_bytes());
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let hex: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!("{}-{}-{}-{}-{}", &hex[..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..])
}

/// Instrument keys per mode, in insertion order without duplicates.
#[derive(Default)]
pub(crate) struct Subscriptions([Vec<String>; 4]);

impl Subscriptions {
    fn add(&mut self, mode: Mode, keys: &[String]) {
        let set = &mut self.0[mode as usize];
        for key in keys {
            if !set.contains(key) {
                set.push(key.clone());
            }
        }
    }

    fn remove(&mut self, keys: &[String]) {
        for set in &mut self.0 {
            set.retain(|k| !keys.contains(k));
        }
    }

    fn clear(&mut self) {
        self.0.iter_mut().for_each(Vec::clear);
    }

    fn snapshot(&self) -> BTreeMap<Mode, Vec<String>> {
        Mode::ALL.into_iter().filter(|m| !self.0[*m as usize].is_empty()).map(|m| (m, self.0[m as usize].clone())).collect()
    }

    /// One `sub` frame per non-empty mode, sent on every (re)open.
    pub fn replay_frames(&self) -> Vec<Message> {
        Mode::ALL
            .into_iter()
            .filter(|m| !self.0[*m as usize].is_empty())
            .map(|m| Message::binary(build_request(RequestMethod::Sub, &self.0[m as usize], Some(m))))
            .collect()
    }
}

fn decode_message(frame: Message) -> Option<Result<FeedResponse, FeederError>> {
    match frame {
        Message::Binary(bytes) => Some(decode_feed(&bytes)),
        _ => None,
    }
}

fn collect_keys<I, S>(keys: I) -> Vec<String>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    keys.into_iter().map(Into::into).collect()
}

/// Streams live market data from the V3 feed; clones share one connection.
/// Callbacks run on the background task, so keep them short.
#[derive(Clone)]
pub struct MarketDataStreamerV3 {
    core: Arc<Core<FeedResponse>>,
}

impl MarketDataStreamerV3 {
    /// Creates a streamer that subscribes `instrument_keys` in `mode` once connected; pass no keys to subscribe later.
    pub fn new<I, S>(configuration: Configuration, instrument_keys: I, mode: Mode) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut subscriptions = Subscriptions::default();
        subscriptions.add(mode, &collect_keys(instrument_keys));
        MarketDataStreamerV3 { core: Core::new(configuration, Endpoint::MarketDataV3, subscriptions, decode_message) }
    }

    streamer_methods!();

    /// Called with each decoded feed message.
    pub fn on_message(&self, f: impl Fn(&FeedResponse) + Send + Sync + 'static) -> &Self {
        self.core.callbacks().message = Some(Arc::new(f));
        self
    }

    /// Subscribes the keys in `mode`; fails with `NotConnected` when the socket is not open.
    pub fn subscribe<I, S>(&self, instrument_keys: I, mode: Mode) -> Result<(), FeederError>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let keys = collect_keys(instrument_keys);
        let mut state = self.core.state();
        state.send(Message::binary(build_request(RequestMethod::Sub, &keys, Some(mode))))?;
        state.subscriptions.add(mode, &keys);
        Ok(())
    }

    /// Stops updates for the keys, whatever their mode.
    pub fn unsubscribe<I, S>(&self, instrument_keys: I) -> Result<(), FeederError>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let keys = collect_keys(instrument_keys);
        let mut state = self.core.state();
        state.send(Message::binary(build_request(RequestMethod::Unsub, &keys, None)))?;
        state.subscriptions.remove(&keys);
        Ok(())
    }

    /// Moves already subscribed keys to `mode`.
    pub fn change_mode<I, S>(&self, instrument_keys: I, mode: Mode) -> Result<(), FeederError>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let keys = collect_keys(instrument_keys);
        let mut state = self.core.state();
        state.send(Message::binary(build_request(RequestMethod::ChangeMode, &keys, Some(mode))))?;
        state.subscriptions.remove(&keys);
        state.subscriptions.add(mode, &keys);
        Ok(())
    }

    /// Forgets the tracked subscriptions so a reconnect does not replay them; sends nothing.
    pub fn clear_subscriptions(&self) {
        self.core.state().subscriptions.clear();
    }

    /// The tracked subscriptions that a reconnect replays, by mode (empty modes omitted).
    pub fn subscriptions(&self) -> BTreeMap<Mode, Vec<String>> {
        self.core.state().subscriptions.snapshot()
    }
}
