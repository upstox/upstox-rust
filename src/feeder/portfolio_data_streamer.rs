//! Portfolio streamer: order, position, holding and GTT order updates as raw JSON text.

use std::sync::Arc;

use tokio_tungstenite::tungstenite::Message;

use super::market_data_streamer_v3::Subscriptions;
use super::streamer::{streamer_methods, Core, Endpoint};
use super::FeederError;
use crate::apis::configuration::Configuration;

fn decode_message(frame: Message) -> Option<Result<String, FeederError>> {
    match frame {
        Message::Text(text) => Some(Ok(text.as_str().to_owned())),
        Message::Binary(bytes) => Some(Ok(String::from_utf8_lossy(&bytes).into_owned())),
        _ => None,
    }
}

/// Streams live portfolio updates; clones share one connection.
/// Callbacks run on the background task, so keep them short.
#[derive(Clone)]
pub struct PortfolioDataStreamer {
    core: Arc<Core<String>>,
    update_types: Option<String>,
}

impl PortfolioDataStreamer {
    /// Creates a streamer for the selected update types (Python's defaults are `true, false, false, false`).
    pub fn new(configuration: Configuration, order_update: bool, position_update: bool, holding_update: bool,
               gtt_update: bool) -> Self {
        // Same order as portfolio_data_feeder.py
        let types: Vec<&str> = [
            (order_update, "order"),
            (holding_update, "holding"),
            (position_update, "position"),
            (gtt_update, "gtt_order"),
        ]
        .into_iter()
        .filter_map(|(on, name)| on.then_some(name))
        .collect();
        let update_types = (!types.is_empty()).then(|| types.join(","));
        let endpoint = Endpoint::Portfolio(update_types.clone());
        PortfolioDataStreamer {
            core: Core::new(configuration, endpoint, Subscriptions::default(), decode_message),
            update_types,
        }
    }

    streamer_methods!();

    /// Called with each update's raw JSON text.
    pub fn on_message(&self, f: impl Fn(&str) + Send + Sync + 'static) -> &Self {
        self.core.callbacks().message = Some(Arc::new(move |message: &String| f(message)));
        self
    }

    /// The `update_types` query value sent to the authorize endpoint, e.g. `order,position`.
    pub fn update_types(&self) -> Option<&str> {
        self.update_types.as_deref()
    }
}
