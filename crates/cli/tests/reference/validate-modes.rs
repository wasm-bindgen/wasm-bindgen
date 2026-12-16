// FLAGS: --validate=untrusted
// FLAGS: --validate=all
// FLAGS: --validate=none
// FLAGS: --debug --validate=none

use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "untrusted")]
extern "C" {
    fn untrusted_import(x: u32) -> u32;
}

#[wasm_bindgen]
extern "C" {
    fn trusted_import(x: u32) -> u32;
}

#[wasm_bindgen]
pub struct Item;

#[wasm_bindgen]
impl Item {
    pub fn consume(self, other: Item) {
        drop(other);
    }
}

#[wasm_bindgen]
pub fn untrusted_export(a: u32, b: &str) -> u32 {
    untrusted_import(a) + trusted_import(a) + b.len() as u32
}

#[wasm_bindgen(trusted)]
pub fn trusted_export(a: u32) -> u32 {
    a
}
