use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = "export class Label {}")]
extern "C" {
    pub type Label;
}
