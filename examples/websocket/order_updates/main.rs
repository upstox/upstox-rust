//! Streams live order updates from the Upstox portfolio stream feed.

use upstox_client::feeder::PortfolioDataStreamer;
use upstox_client::upstox;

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

    // Order updates only; set position, holding or GTT to true to receive those too
    let streamer = PortfolioDataStreamer::new(configuration, true, false, false, false);
    streamer
        .on_open(|| println!("Connection established"))
        .on_close(|code, reason| eprintln!("closed: {code} {reason}"))
        .on_error(|error| eprintln!("error: {error}"))
        .on_message(|message| println!("{message}"));

    if let Err(error) = streamer.connect().await {
        eprintln!("connect failed: {error}");
        std::process::exit(1);
    }

    // Stream until Ctrl+C
    let _ = tokio::signal::ctrl_c().await;
    streamer.disconnect().await;
}
