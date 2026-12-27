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
                crate::pictures::take($name, &$module::WINDOW, &mut s);
            })*
        };
    }
    #[cfg(test)]
    demos!(tests);
}

/// `RUVI_SHOTS=folder`: a test also draws its example, in both modes and at
/// the width of a phone, a page and a desktop. `RUVI_CLICK=More` clicks on
/// that text first, where there is one, and with `RUVI_MOVING=1` it is caught
/// while it moves.
#[cfg(test)]
mod pictures {
    use ruvi::theme::{set, Mode};

    /// The mode is the whole program's, and tests run side by side.
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

    pub fn take(
        name: &str,
        window: &ruvi::WindowConfig,
        s: &mut ruvi::testing::Screen<crate::Page>,
    ) {
        let Some(folder) = std::env::var_os("RUVI_SHOTS") else {
            return;
        };
        let folder = std::path::PathBuf::from(folder);
        let _one = ONE.lock();
        s.resize(640.0, window.height as f32);
        if std::env::var_os("RUVI_MOVING").is_some() {
            s.with_motion();
        }
        if let Some(text) = std::env::var("RUVI_CLICK").ok().filter(|t| s.shows(t)) {
            s.click(&text);
        }
        // What comes a moment later is there too.
        for _ in 0..4 {
            s.wait(0.2);
        }
        for mode in [Mode::Dark, Mode::Light] {
            set(mode);
            for width in [320.0, 640.0, 1100.0] {
                s.resize(width, window.height as f32);
                let file = folder.join(format!("{name}-{width}-{mode:?}.png"));
                s.screenshot(window, file).expect("a picture");
            }
        }
    }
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
