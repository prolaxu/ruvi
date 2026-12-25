//! The way out to `ruvi dev`, from any thread: for libraries that show what
//! they do in its window, as `ruvi-net` does with requests.

use super::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard, PoisonError};

static OUT: Mutex<Option<Sender<String>>> = Mutex::new(None);
static RULES: Mutex<Value> = Mutex::new(Value::Null);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Where messages go, each as a line of JSON.
#[doc(hidden)]
pub fn connect(out: Sender<String>) {
    *lock(&OUT) = Some(out);
}

/// Sends a message to `ruvi dev`, if the app runs in it. It has an `is` field
/// that says what it is.
pub fn send(message: &Value) {
    if let Some(out) = &*lock(&OUT) {
        let _ = out.send(message.to_string());
    }
}

/// What the network tab was told to do with requests.
pub fn rules() -> Value {
    lock(&RULES).clone()
}

#[doc(hidden)]
pub fn set_rules(rules: Value) {
    *lock(&RULES) = rules;
}

/// A message longer than this isn't read: it would fill the memory of
/// whoever reads it.
const LONGEST: u64 = 256 * 1024 * 1024;

/// Both ends of a connection.
pub type Wire = (Box<dyn Read + Send>, Box<dyn Write + Send>);

/// Connects to `ruvi dev` at `address`: the path of a socket, or
/// `tcp:<port>:<secret>` where there are none, as on Windows.
#[doc(hidden)]
pub fn dial(address: &str) -> std::io::Result<Wire> {
    if let Some((port, secret)) = address
        .strip_prefix("tcp:")
        .and_then(|rest| rest.split_once(':'))
    {
        let port: u16 = port.parse().map_err(std::io::Error::other)?;
        let mut stream = TcpStream::connect(("127.0.0.1", port))?;
        // Small messages, and each is waited for.
        stream.set_nodelay(true)?;
        // Anyone on this computer can connect to a port, so it goes first.
        writeln!(stream, "{secret}")?;
        return Ok((Box::new(stream.try_clone()?), Box::new(stream)));
    }
    #[cfg(unix)]
    {
        let stream = std::os::unix::net::UnixStream::connect(address)?;
        Ok((Box::new(stream.try_clone()?), Box::new(stream)))
    }
    #[cfg(not(unix))]
    Err(std::io::ErrorKind::Unsupported.into())
}

/// Calls `take` with each message that comes in, until the other side is
/// gone or `take` returns false. A line that isn't a message is left out, and
/// so is half of one, from a program that crashed as it wrote.
#[doc(hidden)]
pub fn read(from: impl Read, mut take: impl FnMut(Value) -> bool) {
    let mut from = BufReader::new(from);
    let mut line = Vec::new();
    let mut skip = false;
    loop {
        line.clear();
        let got = from.by_ref().take(LONGEST).read_until(b'\n', &mut line);
        if !matches!(got, Ok(n) if n > 0) {
            return;
        }
        let whole = line.last() == Some(&b'\n');
        // The rest of one that is too long isn't one of its own.
        if std::mem::replace(&mut skip, !whole) || !whole {
            continue;
        }
        let message = std::str::from_utf8(&line).ok().and_then(Value::parse);
        if message.is_some_and(|m| !take(m)) {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_is_a_message_and_goes_on() {
        let sent = b"{\"a\":1}\nnonsense\n\xff\xfe\n\n{\"a\":2}\r\n{\"a\":3".as_slice();
        let mut got = Vec::new();
        read(sent, |m| {
            got.push(m.num("a"));
            true
        });
        assert_eq!(got, [1.0, 2.0], "not the half one at the end");
    }

    #[test]
    fn stops_when_told() {
        let mut got = 0;
        read(b"1\n2\n3\n".as_slice(), |_| {
            got += 1;
            got < 2
        });
        assert_eq!(got, 2);
    }
}
