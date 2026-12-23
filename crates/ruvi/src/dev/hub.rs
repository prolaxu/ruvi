//! The way out to `ruvi dev`, from any thread: for libraries that show what
//! they do in its window, as `ruvi-net` does with requests.

use super::Value;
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
