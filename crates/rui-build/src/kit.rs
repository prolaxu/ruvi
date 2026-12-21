//! The built-in modules, imported as `<import src="rui:kit"/>`: a theme
//! (`rui:theme`) and ready-made components (`rui:kit`, which includes the
//! theme). An app's own token, class or component with the same name
//! replaces the kit's, so restyling is a matter of redeclaring a few tokens.

pub const NAMES: &[&str] = &["rui:kit", "rui:theme"];

pub fn source(name: &str) -> Option<&'static str> {
    match name {
        "rui:kit" => Some(include_str!("../kit/kit.rui")),
        "rui:theme" => Some(include_str!("../kit/theme.rui")),
        _ => None,
    }
}
