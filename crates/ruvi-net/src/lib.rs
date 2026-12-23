//! HTTP requests for ruvi apps.
//!
//! ```ignore
//! pub fn refresh(&mut self) {
//!     self.loading = true;
//!     self.load.run(|| ruvi_net::get("https://example.com/posts").send()?.json());
//! }
//! ```
//!
//! [`Request::send`] waits for the answer, so call it in
//! [`ruvi::Background::run`], which keeps it off the UI thread.
//!
//! In a debug build started by `ruvi dev`, every request is listed there, and
//! can be answered with something else, slowed down or made to fail. Tests
//! do the same with [`fake`], and then never touch the network.

mod log;
mod rules;

pub use rules::{fake, Fake, FakeGuard};

use std::fmt;
use std::io::Read;
use std::time::{Duration, Instant};

/// How long a request may take in all, unless [`Request::timeout`] says.
const TIMEOUT: Duration = Duration::from_secs(30);
/// The biggest answer that is read, unless [`Request::max_bytes`] says.
const MAX_BYTES: u64 = 32 * 1024 * 1024;

/// Why there is no answer. An answer with a status like 404 is not an error;
/// [`Response::ok`] makes it one.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// It didn't get there, or nothing came back in time.
    Network(String),
    /// The answer has an error status.
    Status(u16),
    /// The answer isn't what was asked for.
    Body(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Network(e) => write!(f, "no connection: {e}"),
            Error::Status(s) => write!(f, "the server answered with status {s}"),
            Error::Body(e) => write!(f, "the server's answer can't be read: {e}"),
        }
    }
}

impl std::error::Error for Error {}

/// So `?` works in actions that return `Result<_, String>`.
impl From<Error> for String {
    fn from(e: Error) -> String {
        e.to_string()
    }
}

/// A request to send.
#[derive(Clone, Debug)]
pub struct Request {
    method: String,
    url: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
    timeout: Duration,
    max_bytes: u64,
}

/// The answer to a request.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

pub fn get(url: impl Into<String>) -> Request {
    Request::new("GET", url)
}

pub fn post(url: impl Into<String>) -> Request {
    Request::new("POST", url)
}

pub fn put(url: impl Into<String>) -> Request {
    Request::new("PUT", url)
}

pub fn patch(url: impl Into<String>) -> Request {
    Request::new("PATCH", url)
}

pub fn delete(url: impl Into<String>) -> Request {
    Request::new("DELETE", url)
}

impl Request {
    pub fn new(method: &str, url: impl Into<String>) -> Self {
        Self {
            method: method.to_string(),
            url: url.into(),
            headers: Vec::new(),
            body: Vec::new(),
            timeout: TIMEOUT,
            max_bytes: MAX_BYTES,
        }
    }

    pub fn header(mut self, name: &str, value: impl Into<String>) -> Self {
        self.headers.push((name.to_string(), value.into()));
        self
    }

    /// `Authorization: Bearer <token>`.
    pub fn bearer(self, token: &str) -> Self {
        self.header("Authorization", format!("Bearer {token}"))
    }

    pub fn body(mut self, body: impl Into<Vec<u8>>) -> Self {
        self.body = body.into();
        self
    }

    /// Sends `value` as JSON.
    #[cfg(feature = "json")]
    pub fn json(self, value: &impl serde::Serialize) -> Result<Self, Error> {
        let body = serde_json::to_vec(value).map_err(|e| Error::Body(e.to_string()))?;
        Ok(self.header("Content-Type", "application/json").body(body))
    }

    pub fn timeout(mut self, all: Duration) -> Self {
        self.timeout = all;
        self
    }

    /// The biggest answer to read; 32 MB if not given.
    pub fn max_bytes(mut self, most: u64) -> Self {
        self.max_bytes = most;
        self
    }

    /// Sends it and waits for the answer.
    pub fn send(self) -> Result<Response, Error> {
        let entry = log::Entry::start(&self);
        let began = Instant::now();
        let (answer, how) = match rules::answer(&self) {
            Some(answer) => (answer, "faked"),
            None => (self.over_the_network(), ""),
        };
        entry.end(&answer, began.elapsed(), how);
        answer
    }

    fn over_the_network(&self) -> Result<Response, Error> {
        let network = |e: ureq::Error| Error::Network(e.to_string());
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(self.timeout))
            .http_status_as_error(false)
            .build()
            .into();
        let mut request = ureq::http::Request::builder()
            .method(self.method.as_str())
            .uri(&self.url);
        for (name, value) in &self.headers {
            request = request.header(name, value);
        }
        let bad = |e: ureq::http::Error| Error::Network(e.to_string());
        let answer = match self.body.is_empty() {
            true => agent.run(request.body(()).map_err(bad)?),
            false => agent.run(request.body(self.body.as_slice()).map_err(bad)?),
        };
        let mut answer = answer.map_err(network)?;
        let mut body = Vec::new();
        let reader = answer.body_mut().as_reader();
        reader
            .take(self.max_bytes + 1)
            .read_to_end(&mut body)
            .map_err(|e| Error::Network(e.to_string()))?;
        if body.len() as u64 > self.max_bytes {
            let most = self.max_bytes;
            return Err(Error::Body(format!("it is bigger than {most} bytes")));
        }
        let headers = answer.headers().iter().map(|(name, value)| {
            let value = String::from_utf8_lossy(value.as_bytes()).into_owned();
            (name.to_string(), value)
        });
        Ok(Response {
            status: answer.status().as_u16(),
            headers: headers.collect(),
            body,
        })
    }
}

impl Response {
    /// The answer, or an error if its status isn't 200 to 299.
    pub fn ok(self) -> Result<Self, Error> {
        match self.status {
            200..=299 => Ok(self),
            s => Err(Error::Status(s)),
        }
    }

    /// A header, by its name in any case.
    pub fn header(&self, name: &str) -> Option<&str> {
        let mut all = self.headers.iter();
        all.find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    /// The body as text; bytes that aren't UTF-8 become `�`.
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    /// The body read as JSON, or an error if the status is one.
    #[cfg(feature = "json")]
    pub fn json<T: serde::de::DeserializeOwned>(self) -> Result<T, Error> {
        let r = self.ok()?;
        serde_json::from_slice(&r.body).map_err(|e| Error::Body(e.to_string()))
    }
}
