pub mod ui {
    ruvi::include_ui!("app");
}

mod js {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = console)]
        fn error(text: &str);
    }

    #[wasm_bindgen]
    pub fn add_font(bytes: Vec<u8>) {
        ruvi::web::add_font(bytes);
    }

    #[wasm_bindgen]
    pub fn set_dark(dark: bool) {
        use ruvi::theme::{set, Mode};
        set(if dark { Mode::Dark } else { Mode::Light });
        ruvi::web::wake();
    }

    #[wasm_bindgen]
    pub fn open(canvas: web_sys::HtmlCanvasElement) -> Result<(), JsError> {
        use crate::ui::{UiState, WINDOW};
        // For the playground to show why it stopped, and where.
        std::panic::set_hook(Box::new(|why| error(&why.to_string())));
        // It runs until its frame goes.
        std::mem::forget(ruvi::web::mount(canvas, WINDOW, UiState::new(), ())?);
        Ok(())
    }
}
