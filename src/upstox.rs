//! Upstox client setup: access token, HFT routing for orders, sandbox mode and the SDK headers.

use crate::apis::configuration::Configuration;
use crate::apis::Error;

pub const SDK_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const USER_AGENT: &str = concat!("upstox-rust/", env!("CARGO_PKG_VERSION"));
pub const DEFAULT_BASE_PATH: &str = "https://api.upstox.com";
pub const ORDER_BASE_PATH: &str = "https://api-hft.upstox.com";
pub const SANDBOX_BASE_PATH: &str = "https://api-sandbox.upstox.com";

// The only endpoints the sandbox environment serves.
const SANDBOX_PATHS: &[&str] = &[
    "/v2/order/place", "/v2/order/modify", "/v2/order/cancel", "/v2/order/multi/place",
    "/v3/order/place", "/v3/order/modify", "/v3/order/cancel",
];

/// Returns a configuration for the live API that authenticates with `access_token`.
pub fn client(access_token: impl Into<String>) -> Configuration {
    let mut configuration = Configuration::new();
    configuration.oauth_access_token = Some(access_token.into());
    configuration
}

/// Returns a configuration for the sandbox, which serves only order place, modify and cancel calls.
pub fn sandbox_client(access_token: impl Into<String>) -> Configuration {
    let mut configuration = client(access_token);
    configuration.base_path = SANDBOX_BASE_PATH.to_owned();
    configuration.sandbox = true;
    configuration
}

fn is_order_path(path: &str) -> bool {
    // US stock orders are served by the main host, not HFT
    !path.starts_with("/v2/us/") && ["/order/place", "/order/modify", "/order/cancel"].iter().any(|p| path.contains(p))
}

/// Returns the host for `path`; called by every generated API function.
/// Fails without sending the request when a sandbox configuration calls an endpoint the sandbox does not serve.
pub fn base_path<'a, T>(configuration: &'a Configuration, path: &str) -> Result<&'a str, Error<T>> {
    if configuration.sandbox {
        if SANDBOX_PATHS.contains(&path) {
            return Ok(SANDBOX_BASE_PATH);
        }
        return Err(Error::Io(std::io::Error::new(std::io::ErrorKind::Unsupported,
                                                 format!("{path} is not available in sandbox mode"))));
    }
    // A custom base path (e.g. a proxy or test server) disables HFT routing
    if configuration.base_path == DEFAULT_BASE_PATH && is_order_path(path) {
        return Ok(ORDER_BASE_PATH);
    }
    Ok(&configuration.base_path)
}

/// Adds the SDK language and version headers; called by every generated API function.
pub fn sdk_headers(req_builder: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
    req_builder.header("X-Upstox-SDK-Language", "rust").header("X-Upstox-SDK-Version", SDK_VERSION)
}
