//! WebSocket streamers for live market data (protobuf) and portfolio updates (JSON).
//! Both authorize with the configuration's access token, reconnect after an abnormal close and run on a tokio task.

mod market_data_streamer_v3;
mod portfolio_data_streamer;
pub mod proto;
mod streamer;

use std::fmt;
use std::str::FromStr;

pub use market_data_streamer_v3::{build_request, decode_feed, MarketDataStreamerV3, RequestMethod};
pub use portfolio_data_streamer::PortfolioDataStreamer;
pub use streamer::FeederError;

/// Subscription mode of the V3 market data feed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Mode {
    /// Last traded price, time and quantity, and the previous close.
    Ltpc,
    /// Ltpc plus 5-level depth, OHLC candles and other details.
    Full,
    /// Option greeks with the first depth level.
    OptionGreeks,
    /// Full mode with 30-level depth.
    FullD30,
}

impl Mode {
    /// Every mode, in the order subscriptions are replayed after a reconnect.
    pub const ALL: [Mode; 4] = [Mode::Ltpc, Mode::Full, Mode::OptionGreeks, Mode::FullD30];

    /// The wire name: `ltpc`, `full`, `option_greeks` or `full_d30`.
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Ltpc => "ltpc",
            Mode::Full => "full",
            Mode::OptionGreeks => "option_greeks",
            Mode::FullD30 => "full_d30",
        }
    }
}

impl fmt::Display for Mode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Mode {
    type Err = FeederError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Mode::ALL
            .into_iter()
            .find(|m| m.as_str() == s)
            .ok_or_else(|| FeederError::InvalidMode(s.to_owned()))
    }
}
