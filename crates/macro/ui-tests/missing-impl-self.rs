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

    #[wasm_bindgen]
    pub fn make() -> Self {
        Self {}
    }

    #[wasm_bindgen]
    pub fn same(_other: &Self) -> bool {
        true
    }

    #[wasm_bindgen(constructor)]
    pub fn new_optional() -> Option<Self> {
        Some(Self {})
    }

    #[wasm_bindgen]
    pub fn by_value(self: Box<Self>) {}

    const N: usize = 4;

    #[wasm_bindgen]
    pub fn with_array(_bytes: [u8; Self::N]) {}
}

fn main() {}
