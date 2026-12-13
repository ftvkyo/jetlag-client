use wasm_bindgen::prelude::*;

mod log;
mod custom_clay_elements;
mod app;
mod layout;
mod state;
mod update;
mod map;
mod components;
mod views;
mod style;
mod api;

#[wasm_bindgen(start)]
pub fn init() {
    // Enables panic messages with more info
    console_error_panic_hook::set_once();
}