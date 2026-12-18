use wasm_bindgen::prelude::*;

// A `#[wasm_bindgen]` attribute on a variant of a string enum or of a dynamic
// union is not read, whatever it is, unless it is an `is_type_of`.

#[wasm_bindgen]
pub enum Digits {
    Numeric = "numeric",
    #[wasm_bindgen(js_name = "2-digit")]
    TwoDigit = "2-digit",
    #[wasm_bindgen(nonsense)]
    Narrow = "narrow",
    #[wasm_bindgen]
    #[wasm_bindgen(not = an, attribute(at, all), js_name)]
    Wide = "wide",
}

#[wasm_bindgen]
pub enum Union {
    #[wasm_bindgen(js_name = "a")]
    A = "a",
    #[wasm_bindgen(nonsense)]
    B(String),
    #[wasm_bindgen(nonsense, is_type_of = { c: string }, js_name = "c")]
    #[wasm_bindgen(not = an, attribute(at, all))]
    C(JsValue),
    // A `cfg_attr` of anything else is left as it is.
    #[cfg_attr(all(), doc = "A number.", cfg_attr(all(), allow(dead_code)))]
    D(f64),
}

fn main() {}
