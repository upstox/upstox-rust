//! Streams live market data from the Upstox V3 market data feed and prints the last traded price of each update.

use std::time::Duration;

use upstox_client::feeder::proto::feed::FeedUnion;
use upstox_client::feeder::proto::full_feed::FullFeedUnion;
use upstox_client::feeder::proto::{Feed, FeedResponse, Ltpc, Type};
use upstox_client::feeder::{MarketDataStreamerV3, Mode};
use upstox_client::upstox;

/// Returns the LTPC block of a feed in any subscription mode.
fn feed_ltpc(feed: &Feed) -> Option<&Ltpc> {
    match feed.feed_union.as_ref()? {
        FeedUnion::Ltpc(ltpc) => Some(ltpc),
        FeedUnion::FirstLevelWithGreeks(greeks) => greeks.ltpc.as_ref(),
        FeedUnion::FullFeed(full) => match full.full_feed_union.as_ref()? {
            FullFeedUnion::MarketFf(market) => market.ltpc.as_ref(),
            FullFeedUnion::IndexFf(index) => index.ltpc.as_ref(),
        },
    }
}

fn on_message(response: &FeedResponse) {
    if response.r#type() == Type::MarketInfo {
        let segments = response.market_info.as_ref().map_or(0, |info| info.segment_status.len());
        println!("market info update ({segments} segments)");
        return;
    }
    for (key, feed) in &response.feeds {
        if let Some(ltpc) = feed_ltpc(feed) {
            println!("{key} ltp={:.2} ltt={} ltq={} cp={:.2}", ltpc.ltp, ltpc.ltt, ltpc.ltq, ltpc.cp);
        }
    }
}

#[tokio::main]
async fn main() {
    let token = match std::env::var("UPSTOX_ACCESS_TOKEN") {
        Ok(token) if !token.is_empty() => token,
        _ => {
            eprintln!("Set UPSTOX_ACCESS_TOKEN to your Upstox access token");
            std::process::exit(1);
        }
    };
    let configuration = upstox::client(token);

    let streamer = MarketDataStreamerV3::new(configuration, ["NSE_INDEX|Nifty Bank", "NSE_INDEX|Nifty 50"], Mode::Full);
    streamer
        .on_open(|| println!("Connection established"))
        .on_close(|code, reason| eprintln!("closed: {code} {reason}"))
        .on_error(|error| eprintln!("error: {error}"))
        .on_reconnecting(|message| eprintln!("reconnecting: {message}"))
        .on_auto_reconnect_stopped(|message| eprintln!("auto reconnect stopped: {message}"))
        .on_message(on_message);
    streamer.auto_reconnect(true, Duration::from_secs(5), 10);

    if let Err(error) = streamer.connect().await {
        eprintln!("connect failed: {error}");
        std::process::exit(1);
    }

    // Stream until Ctrl+C
    let _ = tokio::signal::ctrl_c().await;
    streamer.disconnect().await;
}
