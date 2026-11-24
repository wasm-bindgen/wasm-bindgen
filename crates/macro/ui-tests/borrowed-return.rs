#![allow(deprecated)]

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Store {
    bytes: Vec<u8>,
    text: String,
}

#[wasm_bindgen]
impl Store {
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn text_mut(&mut self) -> &'_ str {
        &self.text
    }
}

#[wasm_bindgen]
pub fn free_function() -> &'static str {
    "free"
}

#[wasm_bindgen]
impl Store {
    pub fn named<'a>(&'a self) -> &'a [u8] {
        &self.bytes
    }
}

#[wasm_bindgen]
impl Store {
    pub fn not_elided(&self) -> &'static [u8] {
        &[]
    }
}

#[wasm_bindgen]
impl Store {
    pub fn mutable(&mut self) -> &mut [u8] {
        &mut self.bytes
    }
}

#[wasm_bindgen]
impl Store {
    pub fn scalar(&self) -> &u8 {
        &self.bytes[0]
    }
}

#[wasm_bindgen]
impl Store {
    pub async fn deferred(&self) -> &[u8] {
        &self.bytes
    }
}

#[wasm_bindgen]
impl Store {
    #[wasm_bindgen(jspi)]
    pub fn suspendable(&self) -> &[u8] {
        &self.bytes
    }
}

#[wasm_bindgen]
impl Store {
    pub fn borrow_arg(&self, x: &str) -> &str {
        x
    }
}

fn main() {}
