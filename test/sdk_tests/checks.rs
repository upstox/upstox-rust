//! Check counting and reporting shared by the sanity programs.

// sandbox_sanity uses only part of this module.
#![allow(dead_code)]

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use upstox_client::apis::Error;

/// Outcome of an expected-error probe.
pub enum Probe {
    Failed,
    Success,
    ExpectedError,
}

/// Counts checks and failures and prints Python's failure messages.
#[derive(Default)]
pub struct Runner {
    pub checks: u32,
    pub failed: u32,
}

impl Runner {
    /// Counts a failure and prints msg.
    pub fn fail(&mut self, msg: &str) {
        self.failed += 1;
        println!("{msg}");
    }

    /// Counts a failed call and prints msg with the HTTP status and error body.
    pub fn fail_call<E>(&mut self, msg: &str, err: &Error<E>) {
        self.failed += 1;
        println!("{msg}: {}", describe(err));
    }

    /// Counts one call check: exc on Err, msg when good rejects the response.
    pub fn check<T, E>(&mut self, res: &Result<T, Error<E>>, good: impl FnOnce(&T) -> bool, exc: &str, msg: &str) {
        self.checks += 1;
        match res {
            Err(e) => self.fail_call(exc, e),
            Ok(r) if !good(r) => self.fail(msg),
            Ok(_) => {}
        }
    }

    /// A call that must succeed with status "success" and non-null data.
    pub fn ok<T: Serialize, E>(&mut self, res: &Result<T, Error<E>>, exc: &str, msg: &str) {
        self.check(res, good, exc, msg);
    }

    /// Counts an expected-error probe: passes on success or when errors[0]'s code is in codes.
    pub fn probe<T, E>(&mut self, res: &Result<T, Error<E>>, msg: &str, codes: &[&str]) -> Probe {
        self.checks += 1;
        match res {
            Ok(_) => Probe::Success,
            Err(e) if first_error_code(e).is_some_and(|c| codes.contains(&c.as_str())) => Probe::ExpectedError,
            Err(e) => {
                self.fail_call(msg, e);
                Probe::Failed
            }
        }
    }

    /// An expected-error probe; a successful response is printed like Python's print(api_response).
    pub fn expect<T: Serialize, E>(&mut self, res: &Result<T, Error<E>>, msg: &str, codes: &[&str]) {
        if let (Probe::Success, Ok(r)) = (self.probe(res, msg, codes), res) {
            println!("{}", to_json(r));
        }
    }

    /// An expected-error probe whose success must also have status "success" and data.
    pub fn expect_ok<T: Serialize, E>(&mut self, res: &Result<T, Error<E>>, msg: &str, status_msg: &str, codes: &[&str]) {
        if matches!(self.probe(res, msg, codes), Probe::Success) && !res.as_ref().is_ok_and(good) {
            self.fail(status_msg);
        }
    }

    /// An expected-error probe that prints Python's "[ok] <name>: ..." line on a pass.
    pub fn expect_algo<T, E>(&mut self, res: &Result<T, Error<E>>, name: &str, msg: &str, codes: &[&str]) {
        match self.probe(res, msg, codes) {
            Probe::Success => println!("[ok] {name}: Success"),
            Probe::ExpectedError => println!("[ok] {name}: Expected error response"),
            Probe::Failed => {}
        }
    }

    /// Prints the response after label; an error counts as a failure only when err_fails.
    pub fn show<T: Serialize, E>(&mut self, res: &Result<T, Error<E>>, label: &str, exc: &str, err_fails: bool) {
        self.checks += 1;
        match res {
            Ok(r) => println!("{label}{}", to_json(r)),
            Err(e) if err_fails => self.fail_call(exc, e),
            Err(e) => println!("{exc}: {}", describe(e)),
        }
    }

    /// Counts an in-memory model check.
    pub fn model(&mut self, good: bool, msg: &str) {
        self.checks += 1;
        if !good {
            self.fail(msg);
        }
    }

    /// Python's "<Model>() is None" check: the model must build from an empty JSON object.
    pub fn instantiate<T: DeserializeOwned>(&mut self, msg: &str) {
        self.model(serde_json::from_str::<T>("{}").is_ok(), msg);
    }

    /// Python's "<Model>(status=\"success\")" check, as a JSON round trip.
    pub fn status_model<T: DeserializeOwned + Serialize>(&mut self, msg: &str) {
        let built = serde_json::from_str::<T>(r#"{"status":"success"}"#);
        self.model(built.is_ok_and(|m| status_of(&m) == "success"), msg);
    }

    /// Prints the totals; returns true when every check passed.
    pub fn finish(&self) -> bool {
        println!("{} checks, {} failed", self.checks, self.failed);
        self.failed == 0
    }
}

/// True when the response's status is "success" and its data is present.
pub fn good<T: Serialize>(r: &T) -> bool {
    // Every generated response has its own Status enum, so compare through JSON
    serde_json::to_value(r).is_ok_and(|v| v["status"] == "success" && !v["data"].is_null())
}

/// The response's status as a string, or "" when it has none.
pub fn status_of<T: Serialize>(r: &T) -> String {
    serde_json::to_value(r).ok().and_then(|v| v["status"].as_str().map(str::to_owned)).unwrap_or_default()
}

/// True when err is an HTTP error response with the given status code.
pub fn http_status_is<E>(err: &Error<E>, code: u16) -> bool {
    matches!(err, Error::ResponseError(rc) if rc.status.as_u16() == code)
}

/// errors[0].errorCode (or error_code) from an error response body, as Python reads it.
fn first_error_code<E>(err: &Error<E>) -> Option<String> {
    let Error::ResponseError(rc) = err else { return None };
    let body: Value = serde_json::from_str(&rc.content).ok()?;
    let first = &body["errors"][0];
    first["errorCode"].as_str().or_else(|| first["error_code"].as_str()).map(str::to_owned)
}

/// The error text, with the HTTP status and raw body for error responses.
pub fn describe<E>(err: &Error<E>) -> String {
    match err {
        Error::ResponseError(rc) => format!("HTTP {} {}", rc.status.as_u16(), rc.content),
        e => e.to_string(),
    }
}

/// Serializes r for printing, like Python's print(api_response).
pub fn to_json<T: Serialize>(r: &T) -> String {
    serde_json::to_string(r).unwrap_or_else(|e| format!("(unprintable: {e})"))
}
