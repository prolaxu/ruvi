//! Which page is open.

#[derive(ruvi::Store)]
pub struct Nav {
    #[ruvi(default = "todos")]
    pub page: String,
}
