use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/js/shapes.js")]
extern "C" {
    pub type Shape;
}
