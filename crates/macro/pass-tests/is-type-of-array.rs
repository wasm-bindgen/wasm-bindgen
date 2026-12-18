//! An `is_type_of` that starts with an array is the Rust expression it has
//! always been, where the array is not the whole of it.

use wasm_bindgen::prelude::*;

const CHECKS: [fn(&JsValue) -> bool; 1] = [JsValue::is_object];

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [JsValue::is_object, JsValue::is_string][0])]
    pub type First;

    #[wasm_bindgen(is_type_of = [JsValue::is_object, JsValue::is_string][1], extends = First)]
    pub type Second;

    #[wasm_bindgen(is_type_of = CHECKS[0])]
    pub type Named;
}

fn main() {}
