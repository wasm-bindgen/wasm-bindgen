use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = "export class Token {}")]
extern "C" {
    pub type Token;
}
