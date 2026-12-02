use wasm_bindgen::prelude::*;
use wasm_bindgen::Nullable;

#[wasm_bindgen]
pub struct Opt(u32);

#[wasm_bindgen]
impl Opt {
    pub fn sum(&self, other: Option<&Opt>) -> u32 {
        self.0 + other.map_or(0, |o| o.0)
    }
}

#[wasm_bindgen]
pub fn optional_ref(value: Option<&Opt>) -> Option<u32> {
    value.map(|o| o.0)
}

#[wasm_bindgen]
pub fn nullable_ref(value: Nullable<&Opt>) -> Nullable<u32> {
    value.map(|o| o.0)
}

#[wasm_bindgen]
pub fn nullable_option_ref(value: Nullable<Option<&Opt>>) -> bool {
    matches!(value, Nullable::Value(Some(_)))
}
