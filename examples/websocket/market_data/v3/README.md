# Market Stream feed websocket client

This Rust program demonstrates how to connect to the Upstox WebSocket API for streaming live market data. It subscribes to a list of instrument keys and prints the last traded price from each decoded protobuf update.

## Getting Started

These instructions will help you build and run the sample v3 websocket client.

### Prerequisites

You need a Rust toolchain (stable, with `cargo`). Install it from [rustup.rs](https://rustup.rs) if you do not have one.

### Protocol Buffers (Protobuf) Types

The SDK ships the prost types for the v3 feed in `src/feeder/proto/` (exposed as `upstox_client::feeder::proto`), so you do not need to run `protoc` yourself.

To regenerate them from the [proto file](https://assets.upstox.com/feed/market-data-feed/v3/MarketDataFeed.proto), install `protoc` and compile `src/feeder/proto/MarketDataFeedV3.proto` with [prost-build](https://docs.rs/prost-build) 0.14 from a small build script, then replace `src/feeder/proto/market_data_feed_v3.rs` with its output.

### Configuration

The program reads your Upstox API access token from the `UPSTOX_ACCESS_TOKEN` environment variable.

### Running the Program

Run the program from the repository root:

```sh
UPSTOX_ACCESS_TOKEN=... cargo run -p upstox-examples --bin market_data_v3
```

Press Ctrl+C to stop streaming.

## Understanding the Code

The program creates a configuration with your access token and a `MarketDataStreamerV3` for "NSE_INDEX|Nifty Bank" and "NSE_INDEX|Nifty 50" in `Mode::Full`. On connect, the streamer authorizes with the access token, opens the WebSocket and sends the subscription request.

Each message from the server is decoded into a `FeedResponse`; the program finds the LTPC block of each feed (whatever the mode) and prints it. If the connection drops, the streamer reconnects (every 5 seconds, up to 10 times) and subscribes again.

## Support

If you encounter any problems or have any questions about this project, feel free to post it on our [Developer Community](https://community.upstox.com/c/developer-api/15).

## Disclaimer

This is a sample program meant for educational purposes. It may require modifications to work with your specific requirements.
