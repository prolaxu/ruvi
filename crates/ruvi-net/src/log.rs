//! What the network tab of `ruvi dev` shows of each request.

use crate::{Error, Request, Response};
use ruvi::dev::{self, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// The most of a body that is shown.
const SHOWN: usize = 20_000;
/// Headers that hold secrets: their values stay in the app.
const SECRET: &[&str] = &[
    "authorization",
    "proxy-authorization",
    "cookie",
    "set-cookie",
    "x-api-key",
];

static NEXT: AtomicU64 = AtomicU64::new(1);

/// A request in the list, from start to end. Nothing in a release build.
pub(crate) struct Entry(u64);

impl Entry {
    pub fn start(r: &Request) -> Self {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        if cfg!(debug_assertions) {
            dev::send(&Value::map([
                ("is", "request".into()),
                ("id", id.into()),
                ("method", r.method.as_str().into()),
                ("url", r.url.as_str().into()),
                ("headers", headers(&r.headers)),
                ("body", body(&r.body)),
            ]));
        }
        Self(id)
    }

    pub fn end(self, answer: &Result<Response, Error>, took: Duration, how: &str) {
        if !cfg!(debug_assertions) {
            return;
        }
        let nothing = Response::default();
        let (r, error) = match answer {
            Ok(r) => (r, String::new()),
            Err(e) => (&nothing, e.to_string()),
        };
        dev::send(&Value::map([
            ("is", "answer".into()),
            ("id", self.0.into()),
            ("status", u32::from(r.status).into()),
            ("error", error.into()),
            ("ms", (took.as_secs_f64() * 1000.0).into()),
            ("size", r.body.len().into()),
            ("headers", headers(&r.headers)),
            ("body", body(&r.body)),
            ("how", how.into()),
        ]));
    }
}

fn headers(all: &[(String, String)]) -> Value {
    let lines = all.iter().map(|(name, value)| {
        let secret = SECRET.iter().any(|s| name.eq_ignore_ascii_case(s));
        format!("{name}: {}", if secret { "(hidden)" } else { value })
    });
    Value::from(lines.collect::<Vec<_>>())
}

/// A body as text, or how big it is if it isn't text.
fn body(bytes: &[u8]) -> Value {
    match std::str::from_utf8(bytes) {
        Ok(text) => ruvi::clip(text, SHOWN).into(),
        Err(_) => format!("({} bytes that aren't text)", bytes.len()).into(),
    }
}
