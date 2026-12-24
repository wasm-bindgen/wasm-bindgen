#![allow(unused_parens)]

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct A {}

impl A {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {}
    }

    #[wasm_bindgen(constructor)]
    pub fn new_parenthesized() -> (Self) {
        Self {}
    }

    #[wasm_bindgen(constructor)]
    pub fn new_fallible() -> Result<Self, JsError> {
        Ok(Self {})
    }
}

fn main() {}
