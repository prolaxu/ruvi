//! Answers that don't come from the network: from tests, with [`fake`], and
//! from the network tab of `ruvi dev`.

use crate::{Error, Request, Response};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

/// What to do with requests whose method and address match.
#[derive(Clone, Debug, Default)]
pub struct Fake {
    /// Empty for any.
    method: String,
    /// `*` stands for anything.
    url: String,
    answer: Option<Result<Response, Error>>,
    delay: Duration,
}

/// What tests fake, each with the number its guard has.
static FAKES: Mutex<Vec<(u64, Fake)>> = Mutex::new(Vec::new());

/// Answers requests to `url` (where `*` is anything) from now on, until the
/// guard it ends in is dropped:
///
/// ```
/// let _posts = ruvi_net::fake("https://example.com/posts*").text(200, "[]");
/// let answer = ruvi_net::get("https://example.com/posts?page=2").send()?;
/// assert_eq!(answer.text(), "[]");
/// # Ok::<(), ruvi_net::Error>(())
/// ```
///
/// Fakes are for the whole test program, so give tests that run side by side
/// addresses of their own.
pub fn fake(url: &str) -> Fake {
    Fake {
        url: url.to_string(),
        ..Fake::default()
    }
}

impl Fake {
    /// Only requests with this method.
    pub fn method(mut self, method: &str) -> Self {
        self.method = method.to_string();
        self
    }

    /// Takes this long to answer.
    pub fn after(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Answers with this status and text.
    pub fn text(self, status: u16, body: &str) -> FakeGuard {
        self.with(Ok(Response {
            status,
            headers: Vec::new(),
            body: body.as_bytes().to_vec(),
        }))
    }

    /// Fails, as without a connection.
    pub fn offline(self) -> FakeGuard {
        self.with(Err(Error::Network("offline".into())))
    }

    /// Answers with `answer`.
    pub fn with(mut self, answer: Result<Response, Error>) -> FakeGuard {
        self.answer = Some(answer);
        let mut all = FAKES.lock().unwrap_or_else(PoisonError::into_inner);
        let id = all.last().map_or(0, |(id, _)| id + 1);
        all.push((id, self));
        FakeGuard(id)
    }

    fn matches(&self, r: &Request) -> bool {
        (self.method.is_empty() || self.method.eq_ignore_ascii_case(&r.method))
            && like(&self.url, &r.url)
    }

    /// From the network tab: `{url, method, status, body, delay, off}`.
    fn read(rule: &ruvi::dev::Value) -> Self {
        let status = rule.num("status") as u16;
        let answer = match rule.text("then") {
            "fail" => Some(Err(Error::Network("made to fail in ruvi dev".into()))),
            "answer" => Some(Ok(Response {
                status: if status == 0 { 200 } else { status },
                headers: Vec::new(),
                body: rule.text("body").as_bytes().to_vec(),
            })),
            _ => None,
        };
        Self {
            method: rule.text("method").to_string(),
            url: rule.text("url").to_string(),
            answer,
            delay: Duration::from_millis(rule.num("delay").clamp(0.0, 60_000.0) as u64),
        }
    }
}

/// Keeps a [`fake`] answer in place until it is dropped.
#[must_use = "the fake answer is gone when this is dropped"]
#[derive(Debug)]
pub struct FakeGuard(u64);

impl Drop for FakeGuard {
    fn drop(&mut self) {
        let mut all = FAKES.lock().unwrap_or_else(PoisonError::into_inner);
        all.retain(|(id, _)| *id != self.0);
    }
}

/// The answer a fake or a rule has for `r`; `None` to ask the network. Waits
/// as long as the rule says, either way.
pub(crate) fn answer(r: &Request) -> Option<Result<Response, Error>> {
    let faked = {
        let all = FAKES.lock().unwrap_or_else(PoisonError::into_inner);
        // The newest wins.
        all.iter()
            .rev()
            .map(|(_, f)| f)
            .find(|f| f.matches(r))
            .cloned()
    };
    let rule = faked.or_else(|| {
        if !cfg!(debug_assertions) {
            return None;
        }
        let rules = ruvi::dev::rules();
        rules.items().iter().map(Fake::read).find(|f| f.matches(r))
    })?;
    std::thread::sleep(rule.delay);
    rule.answer
}

/// Whether `text` is like `pattern`, where `*` is any text.
fn like(pattern: &str, text: &str) -> bool {
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or("");
    let Some(mut rest) = text.strip_prefix(first) else {
        return false;
    };
    let mut parts = parts.peekable();
    if parts.peek().is_none() {
        return rest.is_empty();
    }
    while let Some(part) = parts.next() {
        if parts.peek().is_none() {
            return rest.ends_with(part);
        }
        let Some(at) = rest.find(part) else {
            return false;
        };
        rest = &rest[at + part.len()..];
    }
    true
}

#[cfg(test)]
mod tests {
    use super::like;

    #[test]
    fn stars_stand_for_anything() {
        for (pattern, text, yes) in [
            ("a", "a", true),
            ("a", "ab", false),
            ("a*", "ab", true),
            ("*", "", true),
            ("*b", "ab", true),
            ("*b", "abc", false),
            ("a*c*e", "abcde", true),
            ("a*c*e", "abde", false),
            ("ab*b", "ab", false),
        ] {
            assert_eq!(like(pattern, text), yes, "{pattern} {text}");
        }
    }
}
