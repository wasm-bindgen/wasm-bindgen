use wasm_bindgen::prelude::*;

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
