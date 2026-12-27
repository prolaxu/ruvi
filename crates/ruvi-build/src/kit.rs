//! The built-in modules, imported as `<import src="ruvi:kit"/>`: a theme
//! (`ruvi:theme`) and ready-made components (`ruvi:kit`, which includes the
//! theme and every component).
//!
//! Each component is a file of its own, `kit/<section>/<component>.rui`, and
//! can be imported alone (`ruvi:kit/buttons/btn`), as can a section
//! (`ruvi:kit/buttons`). An app's own token, class or component with the same
//! name replaces the kit's, so restyling is a matter of redeclaring a few
//! tokens.

/// `"kit/buttons"` is the module `ruvi:kit/buttons`, from `kit/buttons.rui`.
macro_rules! modules {
    ($($path:literal,)*) => {
        &[
            ("ruvi:kit", include_str!("../kit/kit.rui")),
            ("ruvi:theme", include_str!("../kit/theme.rui")),
            $((concat!("ruvi:", $path), include_str!(concat!("../", $path, ".rui"))),)*
        ]
    };
}

/// `import "ruvi:route";`: a store, and no components.
pub const ROUTE: &str = "ruvi:route";
pub const ROUTE_CODE: &str = include_str!("../rust/route.rs");

/// Name and source of every built-in module.
const MODULES: &[(&str, &str)] = modules![
    "kit/layout",
    "kit/layout/page",
    "kit/layout/layout",
    "kit/layout/toolbar",
    "kit/layout/toolbar-title",
    "kit/layout/space",
    "kit/layout/separator",
    "kit/layout/heading",
    "kit/layout/section",
    "kit/layout/splitter",
    "kit/layout/page-sticky",
    "kit/layout/page-scroller",
    "kit/layout/bar",
    "kit/layout/window-bar",
    "kit/layout/slide-transition",
    "kit/layout/intersection",
    "kit/layout/parallax",
    "kit/card",
    "kit/card/card",
    "kit/card/card-section",
    "kit/card/card-actions",
    "kit/buttons",
    "kit/buttons/btn",
    "kit/buttons/btn-group",
    "kit/buttons/btn-toggle",
    "kit/buttons/btn-option",
    "kit/buttons/fab",
    "kit/buttons/fab-action",
    "kit/inputs",
    "kit/inputs/form",
    "kit/inputs/input",
    "kit/inputs/textarea",
    "kit/inputs/field",
    "kit/inputs/field-frame",
    "kit/inputs/checkbox",
    "kit/inputs/toggle",
    "kit/inputs/radio",
    "kit/inputs/option-group",
    "kit/inputs/number-input",
    "kit/inputs/search",
    "kit/inputs/rating",
    "kit/inputs/time",
    "kit/inputs/date",
    "kit/inputs/color-picker",
    "kit/inputs/file",
    "kit/inputs/uploader",
    "kit/lists",
    "kit/lists/list",
    "kit/lists/item",
    "kit/lists/item-section",
    "kit/lists/item-label",
    "kit/lists/expansion-item",
    "kit/lists/tree-item",
    "kit/lists/infinite-scroll",
    "kit/lists/slide-item",
    "kit/lists/pull-to-refresh",
    "kit/display",
    "kit/display/avatar",
    "kit/display/badge",
    "kit/display/chip",
    "kit/display/kbd",
    "kit/display/stat",
    "kit/display/empty-state",
    "kit/display/carousel",
    "kit/display/carousel-slide",
    "kit/display/chat-message",
    "kit/feedback",
    "kit/feedback/banner",
    "kit/feedback/linear-progress",
    "kit/feedback/skeleton",
    "kit/feedback/spinner",
    "kit/feedback/spinner-dots",
    "kit/feedback/spinner-bars",
    "kit/feedback/spinner-grid",
    "kit/feedback/spinner-ios",
    "kit/feedback/spinner-puff",
    "kit/feedback/spinner-orbit",
    "kit/feedback/loading-bar",
    "kit/feedback/loading",
    "kit/feedback/circular-progress",
    "kit/feedback/inner-loading",
    "kit/navigation",
    "kit/navigation/tabs",
    "kit/navigation/tab",
    "kit/navigation/tab-panel",
    "kit/navigation/breadcrumbs",
    "kit/navigation/breadcrumb",
    "kit/navigation/pagination",
    "kit/navigation/steps",
    "kit/navigation/step",
    "kit/data",
    "kit/data/data-table",
    "kit/data/markup-table",
    "kit/data/tr",
    "kit/data/td",
    "kit/data/th",
    "kit/data/popup-edit",
    "kit/data/timeline",
    "kit/data/timeline-entry",
    "kit/overlays",
    "kit/overlays/dialog",
    "kit/overlays/drawer",
    "kit/overlays/bottom-sheet",
    "kit/overlays/bottom-sheet-item",
    "kit/overlays/menu",
    "kit/overlays/submenu",
    "kit/overlays/menu-item",
    "kit/overlays/btn-dropdown",
    "kit/overlays/select",
    "kit/overlays/select-option",
    "kit/overlays/notify",
    "kit/overlays/confirm",
    "kit/overlays/tooltip",
    "kit/overlays/popover",
    "kit/overlays/context-menu",
    "kit/overlays/autocomplete",
    "kit/sliders",
    "kit/sliders/slider",
    "kit/sliders/range",
    "kit/sliders/knob",
];

/// The names `<import src>` accepts.
pub fn names() -> impl Iterator<Item = &'static str> {
    MODULES.iter().map(|(n, _)| *n)
}

pub fn source(name: &str) -> Option<&'static str> {
    MODULES.iter().find(|(n, _)| *n == name).map(|(_, s)| *s)
}

/// The module of component `name` in `from`: `btn` in `ruvi:kit` is
/// `ruvi:kit/buttons/btn`.
pub fn component(from: &str, name: &str) -> Option<&'static str> {
    names().find(|m| {
        let own = m
            .strip_prefix(from)
            .is_some_and(|r| r.is_empty() || r.starts_with('/'));
        // Sections are `ruvi:kit/inputs`; components are one deeper.
        own && m.matches('/').count() == 2 && m.rsplit('/').next() == Some(name)
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    #[test]
    fn every_file_is_a_module() {
        let kit = Path::new(env!("CARGO_MANIFEST_DIR")).join("kit");
        let mut dirs = vec![kit.clone()];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).expect("the kit's folder") {
                let path = entry.expect("an entry").path();
                if path.is_dir() {
                    dirs.push(path);
                    continue;
                }
                let name = path.strip_prefix(&kit).expect("in the kit");
                let name = crate::shown(&name.with_extension(""));
                let module = match name.as_str() {
                    "kit" | "theme" => format!("ruvi:{name}"),
                    _ => format!("ruvi:kit/{name}"),
                };
                assert!(
                    super::source(&module).is_some(),
                    "add {name} to MODULES in src/kit.rs"
                );
            }
        }
    }

    /// An app that imports all of `ruvi:kit` has the types of every component
    /// in one place.
    #[test]
    fn no_two_components_name_a_type_alike() {
        let mut seen = std::collections::BTreeMap::new();
        for (module, source) in super::MODULES {
            let types = source.lines().filter_map(|l| {
                let l = l.strip_prefix("pub ")?;
                let l = l
                    .strip_prefix("struct ")
                    .or_else(|| l.strip_prefix("enum "))?;
                l.split(|c: char| !c.is_alphanumeric()).next()
            });
            // These two are each component's own.
            for name in types.filter(|n| !["Props", "Emits"].contains(n)) {
                if let Some(other) = seen.insert(name, module) {
                    panic!("{module} and {other} both have a type {name}");
                }
            }
        }
        assert!(seen.len() > 5, "it finds them: {seen:?}");
    }
}
