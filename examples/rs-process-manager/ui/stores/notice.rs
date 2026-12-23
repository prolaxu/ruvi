//! Messages over the table, filled by `src/app.rs`.

/// The "End task?" confirmation and the short notice after an action.
#[derive(ruvi::Store)]
pub struct Notice {
    /// The process being confirmed; 0 when none.
    pub pid: i32,
    pub name: String,
    pub toast: String,
    pub error: bool,
}

impl Notice {
    pub fn confirming(&self) -> bool {
        self.pid > 0
    }

    pub fn has_toast(&self) -> bool {
        !self.toast.is_empty()
    }
}
