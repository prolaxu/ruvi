//! The live examples of the website: every page in `demos/`, and the counter.
//! `../live.js` puts them on the page; `../build.sh` builds this.

/// The page of an example. One type for all, so that the engine is in here once
/// and not a hundred times: that takes minutes and gigabytes to compile, and
/// megabytes to download.
#[cfg(any(test, target_family = "wasm"))]
type Page = Box<dyn ruvi::View>;

#[allow(dead_code)]
mod pages {
    include!(concat!(env!("OUT_DIR"), "/demos.rs"));

    #[cfg(target_family = "wasm")]
    macro_rules! mount {
        ($($name:literal $module:ident,)*) => {
            /// Runs the example `name` on `canvas`, if there is one.
            pub fn mount(
                name: &str,
                canvas: web_sys::HtmlCanvasElement,
            ) -> Option<Result<ruvi::Opened, ruvi::Error>> {
                Some(match name {
                    $($name => {
                        let page: crate::Page = Box::<$module::UiState>::default();
                        ruvi::web::mount(canvas, $module::WINDOW, page, ())
                    })*
                    _ => return None,
                })
            }
        };
    }
    #[cfg(target_family = "wasm")]
    demos!(mount);

    #[cfg(test)]
    macro_rules! tests {
        ($($name:literal $module:ident,)*) => {
            $(#[test]
            fn $module() {
                let page: crate::Page = Box::<$module::UiState>::default();
                let mut s = ruvi::testing::Screen::with_size(page, 640.0, $module::WINDOW.height as f32);
                s.check();
                // As narrow as on a phone.
                s.resize(320.0, $module::WINDOW.height as f32);
                s.check();
            })*
        };
    }
    #[cfg(test)]
    demos!(tests);
}

#[cfg(target_family = "wasm")]
mod js {
    use wasm_bindgen::prelude::*;

    /// A font for all examples; see `ruvi::web::add_font`.
    #[wasm_bindgen]
    pub fn add_font(bytes: Vec<u8>) {
        ruvi::web::add_font(bytes);
    }

    /// An example that runs.
    #[wasm_bindgen]
    pub struct Demo(ruvi::Opened);

    #[wasm_bindgen]
    impl Demo {
        /// Ends it. Its canvas can't be used again.
        pub fn close(&self) {
            self.0.close();
        }

        #[wasm_bindgen(getter)]
        pub fn running(&self) -> bool {
            self.0.is_open()
        }
    }

    #[wasm_bindgen]
    pub fn open(name: &str, canvas: web_sys::HtmlCanvasElement) -> Result<Demo, JsError> {
        let opened = match name {
            "counter" => {
                use counter::ui::{UiState, WINDOW};
                let page: crate::Page = Box::new(UiState::new());
                ruvi::web::mount(canvas, WINDOW, page, ())
            }
            _ => crate::pages::mount(name, canvas)
                .ok_or_else(|| JsError::new(&format!("no example {name}")))?,
        };
        Ok(Demo(opened?))
    }
}
