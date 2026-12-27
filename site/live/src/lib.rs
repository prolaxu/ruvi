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
                crate::heights::note($name, &$module::WINDOW, &mut s);
                crate::menus::walk($name, &$module::WINDOW, &mut s);
            })*
        };
    }
    #[cfg(test)]
    demos!(tests);
}

/// The menu of the dashboard opens pages, and not just other titles.
#[cfg(test)]
mod menus {
    pub fn walk(
        name: &str,
        window: &ruvi::WindowConfig,
        s: &mut ruvi::testing::Screen<crate::Page>,
    ) {
        if name != "showcase-shop" {
            return;
        }
        // What only that page shows.
        let pages = [
            ("Products", "Order 20"),
            ("Orders", "House blend, 500 g, €13.00"),
            ("Customers", "Taipei"),
            ("Overview", "Busiest days"),
        ];
        for width in [1100.0, 320.0] {
            s.resize(width, window.height as f32);
            for (page, _) in pages {
                // On a phone the menu is over the page, and closes by itself.
                if s.count(page) == 0 {
                    s.click("\u{f0c9}"); // the icon of the menu's button
                    s.wait(0.5);
                }
                s.click(page);
                s.wait(0.5);
                for (other, only) in pages {
                    assert_eq!(
                        s.shows(only),
                        other == page,
                        "{only} on {page}, {width} wide"
                    );
                }
                s.check();
                if let Some(folder) = std::env::var_os("RUVI_SHOTS") {
                    let file =
                        std::path::Path::new(&folder).join(format!("shop-{page}-{width}.png"));
                    s.screenshot(window, file).expect("a picture");
                }
            }
        }
        s.resize(1100.0, window.height as f32);
        s.click("Customers");
        s.click("Ada Berg");
        assert!(s.shows("House blend, 1 kg, €24.00") && !s.shows("Tom Okoro"));
        s.click("Send");
        assert_eq!(s.count("Sent"), 3, "the filter and both of hers");
    }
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

/// `RUVI_HEIGHTS=file`: a test also adds a line about its example: its name, its
/// height, and how far down it draws at the width of a phone and of a page.
/// `../heights.py` makes `heights.json` of them.
#[cfg(test)]
mod heights {
    pub fn note(
        name: &str,
        window: &ruvi::WindowConfig,
        s: &mut ruvi::testing::Screen<crate::Page>,
    ) {
        use std::io::Write;
        let Some(file) = std::env::var_os("RUVI_HEIGHTS") else {
            return;
        };
        let height = window.height as f32;
        let mut end = |width| {
            s.resize(width, height);
            s.wait(0.5);
            let seen = |b: &&ruvi::BoxInstance| {
                let border = b.extra[0] > 0.0 && b.border_color[3] > 0.0;
                b.rect[2] > 0.0 && (border || b.bg_color_start[3] > 0.0 || b.bg_color_end[3] > 0.0)
            };
            let boxes = s.drawn().iter().filter(seen);
            let boxes = boxes.map(|b| b.rect[1] + b.rect[3]).filter(|b| *b < height);
            let texts = s.texts().into_iter().filter(|t| !t.is_empty());
            let texts = texts.filter_map(|t| s.place_of(t)).map(|r| r.y + r.h);
            boxes
                .chain(texts.filter(|b| *b < height))
                .fold(0.0, f32::max)
        };
        let line = format!("{name} {height} {} {}\n", end(320.0), end(740.0));
        let mut to = std::fs::File::options();
        let mut to = to.create(true).append(true).open(file).expect("the file");
        to.write_all(line.as_bytes()).expect("written");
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

    /// All examples, dark or light as the page around them.
    #[wasm_bindgen]
    pub fn set_dark(dark: bool) {
        use ruvi::theme::{set, Mode};
        set(if dark { Mode::Dark } else { Mode::Light });
        ruvi::web::wake();
    }

    /// Whether the example had something to scroll, for the last turn of the
    /// wheel.
    #[wasm_bindgen]
    pub fn wheel_used() -> bool {
        ruvi::web::wheel_used()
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
