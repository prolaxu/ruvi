//! The built-in modules, imported as `<import src="rui:kit"/>`: a theme
//! (`rui:theme`) and ready-made components (`rui:kit`, which includes the
//! theme and every part). Each part can also be imported alone, like
//! `rui:kit/buttons`. An app's own token, class or component with the same
//! name replaces the kit's, so restyling is a matter of redeclaring a few
//! tokens.

/// Name and source of every built-in module.
const MODULES: &[(&str, &str)] = &[
    ("rui:kit", include_str!("../kit/kit.rui")),
    ("rui:theme", include_str!("../kit/theme.rui")),
    ("rui:kit/layout", include_str!("../kit/layout.rui")),
    ("rui:kit/card", include_str!("../kit/card.rui")),
    ("rui:kit/buttons", include_str!("../kit/buttons.rui")),
    ("rui:kit/inputs", include_str!("../kit/inputs.rui")),
    ("rui:kit/lists", include_str!("../kit/lists.rui")),
    ("rui:kit/display", include_str!("../kit/display.rui")),
    ("rui:kit/feedback", include_str!("../kit/feedback.rui")),
    ("rui:kit/navigation", include_str!("../kit/navigation.rui")),
    ("rui:kit/data", include_str!("../kit/data.rui")),
    ("rui:kit/overlays", include_str!("../kit/overlays.rui")),
    ("rui:kit/sliders", include_str!("../kit/sliders.rui")),
];

/// The names `<import src>` accepts.
pub fn names() -> impl Iterator<Item = &'static str> {
    MODULES.iter().map(|(n, _)| *n)
}

pub fn source(name: &str) -> Option<&'static str> {
    MODULES.iter().find(|(n, _)| *n == name).map(|(_, s)| *s)
}
