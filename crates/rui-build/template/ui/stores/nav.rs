//! Which page is open.

#[derive(rui::Store)]
pub struct Nav {
    #[rui(default = "todos")]
    pub page: String,
}
