# WebSocket Feeds

The feeder module (`upstox_client::feeder`) connects to the Upstox WebSocket feeds for live market data and portfolio updates:

1. **Market data streamer V3** (`MarketDataStreamerV3`): real-time market updates for the instruments you subscribe to, decoded from protobuf.
2. **Portfolio data streamer** (`PortfolioDataStreamer`): real-time order, position, holding and GTT order updates as JSON.

Both streamers authenticate with the access token of the `Configuration` you pass in, reconnect automatically after an abnormal disconnect, and replay your market data subscriptions after every reconnect. They run on a background tokio task, so `connect` must be called inside a tokio runtime.

The protobuf types are generated ahead of time and ship with the crate (`upstox_client::feeder::proto`), so you do not need `protoc`.

Runnable samples (read the token from `UPSTOX_ACCESS_TOKEN`):

- [market_data/v3](market_data/v3) streams market data for Nifty 50 and Nifty Bank.
- [order_updates](order_updates) streams order updates.

## Market data streamer V3

```rust
use upstox_client::feeder::{MarketDataStreamerV3, Mode};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let streamer = MarketDataStreamerV3::new(configuration, ["NSE_INDEX|Nifty 50", "NSE_INDEX|Nifty Bank"], Mode::Full);
    streamer.on_message(|feed| {
        for key in feed.feeds.keys() {
            println!("update for {key}");
        }
    });
    if let Err(error) = streamer.connect().await {
        eprintln!("connect failed: {error}");
        return;
    }

    // Stream until Ctrl+C
    let _ = tokio::signal::ctrl_c().await;
    streamer.disconnect().await;
}
```

You authenticate with an access token, create the streamer with instrument keys and a mode, and connect. Each update arrives as a `&FeedResponse` (the prost type generated from `MarketDataFeedV3.proto`, in `upstox_client::feeder::proto`). [market_data/v3/main.rs](market_data/v3/main.rs) shows how to read the last traded price from each feed mode.

### Modes

- `Mode::Ltpc` (`ltpc`): the latest trade only: last traded price, time and quantity, and the previous close.
- `Mode::Full` (`full`): latest trade prices, D5 depth, 1-minute, 30-minute and daily candles, plus additional details.
- `Mode::OptionGreeks` (`option_greeks`): option greeks only.
- `Mode::FullD30` (`full_d30`): full mode data plus 30 market level quotes.

`Mode` implements `FromStr` and `Display` with these wire names, e.g. `"ltpc".parse::<Mode>()`.

### Functions

1. `MarketDataStreamerV3::new(configuration, keys, mode)`: creates the streamer; the keys are subscribed in `mode` on connect. Pass an empty list to subscribe later.
2. `connect().await`: authorizes and connects, then serves the socket on a background task; returns `Err(FeederError)` if the first connection fails.
3. `subscribe(keys, mode)`: subscribes the keys in the given mode; `Err(FeederError::NotConnected)` when not connected.
4. `unsubscribe(keys)`: stops updates for the keys.
5. `change_mode(keys, mode)`: switches already subscribed keys to another mode.
6. `clear_subscriptions()`: forgets tracked subscriptions so they are not replayed on reconnect.
7. `subscriptions()`: the tracked subscriptions by mode.
8. `disconnect().await`: closes the connection without reconnecting and waits for the background task.
9. `auto_reconnect(enable, interval, retry_count)`: configures auto-reconnect. Defaults: enabled, 1 second, 5 retries.
10. `is_connected()`: whether the socket is open.

Keys can be any iterable of strings: an array of `&str`, a `Vec<String>`, and so on. The streamer is cheap to clone, and every clone controls the same connection, so you can move a clone into a callback.

### Callbacks

Each setter takes a closure, replaces any earlier one and returns `&Self`, so calls can be chained.

- `on_open(|| ...)`: the connection is established (also after each reconnect).
- `on_close(|code: u16, reason: &str| ...)`: the connection closed.
- `on_error(|error: &FeederError| ...)`: a connection, decode or reconnect error occurred.
- `on_reconnecting(|message: &str| ...)`: a reconnect attempt is starting.
- `on_auto_reconnect_stopped(|message: &str| ...)`: auto-reconnect stopped (retries exhausted, disabled by the client, or the token was rejected).
- `on_message(|feed: &FeedResponse| ...)`: a market update arrived.

Callbacks run on the streamer's background task, so keep them short and hand heavy work to another task, e.g. through a channel.

### Subscribe, change mode and unsubscribe

```rust
use std::time::Duration;

use upstox_client::feeder::{MarketDataStreamerV3, Mode};
use upstox_client::upstox;

const KEYS: [&str; 2] = ["NSE_EQ|INE020B01018", "NSE_EQ|INE467B01029"];

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let streamer = MarketDataStreamerV3::new(configuration, Vec::<String>::new(), Mode::Full);
    let handle = streamer.clone();
    streamer
        .on_open(move || {
            println!("Connected. Subscribing to instrument keys.");
            if let Err(error) = handle.subscribe(KEYS, Mode::Full) {
                println!("subscribe failed: {error}");
            }
        })
        .on_message(|feed| println!("{} feeds", feed.feeds.len()));

    if streamer.connect().await.is_ok() {
        tokio::time::sleep(Duration::from_secs(5)).await;
        println!("Changing subscription mode to ltpc...");
        let _ = streamer.change_mode(KEYS, Mode::Ltpc);

        tokio::time::sleep(Duration::from_secs(5)).await;
        println!("Unsubscribing from instrument keys.");
        let _ = streamer.unsubscribe(KEYS);
    }

    streamer.disconnect().await;
}
```

### Auto-reconnect

```rust
use std::time::Duration;

use upstox_client::feeder::{MarketDataStreamerV3, Mode};
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    let streamer = MarketDataStreamerV3::new(configuration, ["NSE_INDEX|Nifty 50"], Mode::Ltpc);
    streamer
        .on_reconnecting(|message| println!("reconnecting: {message}"))
        .on_auto_reconnect_stopped(|message| println!("{message}"))
        .on_message(|_feed| {});

    // Retry every 10 seconds, at most 3 times; use (false, Duration::ZERO, 0) to disable
    streamer.auto_reconnect(true, Duration::from_secs(10), 3);

    if streamer.connect().await.is_ok() {
        tokio::time::sleep(Duration::from_secs(60)).await;
    }

    streamer.disconnect().await;
}
```

## Portfolio data streamer

```rust
use upstox_client::feeder::PortfolioDataStreamer;
use upstox_client::upstox;

#[tokio::main]
async fn main() {
    let configuration = upstox::client("{your_access_token}");

    // Order, position, holding and GTT order updates
    let streamer = PortfolioDataStreamer::new(configuration, true, true, true, true);
    streamer
        .on_open(|| println!("connection opened"))
        .on_message(|message| println!("{message}"));
    if streamer.connect().await.is_ok() {
        // Stream until Ctrl+C
        let _ = tokio::signal::ctrl_c().await;
    }

    streamer.disconnect().await;
}
```

`PortfolioDataStreamer::new(configuration, order_update, position_update, holding_update, gtt_update)` selects the update types. Messages are delivered to `on_message(|message: &str| ...)` as raw JSON text; parse them with `serde_json` if needed. `connect`, `disconnect`, `auto_reconnect`, `is_connected` and the lifecycle callbacks behave as for the market data streamer.
