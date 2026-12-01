# Portfolio Stream Feed WebSocket Client

This Rust program demonstrates how to connect to the Upstox WebSocket API for streaming live order updates. It receives the order updates and prints them to the console.

## Getting Started

These instructions will help you build and run the sample websocket client.

### Prerequisites

You need a Rust toolchain (stable, with `cargo`). Install it from [rustup.rs](https://rustup.rs) if you do not have one.

### Configuration

The program reads your Upstox API access token from the `UPSTOX_ACCESS_TOKEN` environment variable.

### Running the Program

Run the program from the repository root:

```sh
UPSTOX_ACCESS_TOKEN=... cargo run -p upstox-examples --bin order_updates
```

Press Ctrl+C to stop streaming.

## Understanding the Code

The program creates a configuration with your access token and a `PortfolioDataStreamer` with order updates enabled. On connect, the streamer authorizes with the access token and opens the WebSocket connection.

Each order update arrives as a JSON message, which the program prints to the console. Pass `true` for the position, holding or GTT flags of `PortfolioDataStreamer::new` to receive those updates as well.

## Support

If you encounter any problems or have any questions about this project, feel free to post it on our [Developer Community](https://community.upstox.com/c/developer-api/15).

## Disclaimer

This is a sample program meant for educational purposes. It may require modifications to work with your specific requirements.
