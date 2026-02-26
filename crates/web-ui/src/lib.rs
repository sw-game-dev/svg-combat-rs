//! Web UI module for WASM-based SVG rendering
//!
//! This crate provides interactive SVG rendering in the browser using
//! Rust compiled to WebAssembly.

use wasm_bindgen::prelude::*;

pub mod animation;
pub mod input;
pub mod renderer;
pub mod svg;

pub use animation::{Animation, AnimationController, Keyframe};
pub use input::InputHandler;
pub use renderer::Renderer;
pub use svg::{SvgBuilder, SvgElement};

/// Initialize the web UI system
#[wasm_bindgen]
pub fn init() -> Result<(), JsValue> {
    #[cfg(feature = "console_log")]
    {
        console_error_panic_hook::set_once();
        web_sys::console::log_1(&"Game-lib web-ui initialized".into());
    }
    Ok(())
}

/// Utility function to get the window object
pub fn window() -> web_sys::Window {
    web_sys::window().expect("no global `window` exists")
}

/// Utility function to get the document object
pub fn document() -> web_sys::Document {
    window()
        .document()
        .expect("should have a document on window")
}

/// Setup panic hook for better error messages in the browser
#[wasm_bindgen]
pub fn setup_panic_hook() {
    #[cfg(feature = "console_log")]
    console_error_panic_hook::set_once();
}
