// `readonly` on a struct applies to every public field. With
// `deny(unused_variables)` an attribute the macro does not consume shows up
// as `unused variable: <attr>`, so this fails if `readonly` is not read.
#![deny(unused_variables)]

use wasm_bindgen::prelude::*;

#[wasm_bindgen(readonly)]
pub struct ReadonlyStruct {
    pub a: u32,
    pub b: u32,
}

#[wasm_bindgen(readonly)]
pub struct MixedStruct {
    #[wasm_bindgen(readonly)]
    pub a: u32,
    #[wasm_bindgen(getter_with_clone)]
    pub cloned: String,
    #[wasm_bindgen(skip)]
    pub skipped: u32,
    hidden: u32,
}

fn main() {}
