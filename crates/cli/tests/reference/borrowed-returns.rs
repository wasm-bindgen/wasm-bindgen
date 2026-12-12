// Reference test for `&[T]` and `&str` returns borrowed from `&self` or
// `&mut self`. JS copies the data out of wasm memory and frees nothing, as
// the data stays owned by the object.
//
// `Option`, `Result` and `&mut` returns of `&'static` slices stay views.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Store {
    bytes: Vec<u8>,
    floats: Vec<f64>,
    text: String,
    values: Vec<JsValue>,
    strs: Vec<&'static str>,
}

#[wasm_bindgen]
impl Store {
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn floats(&mut self) -> &'_ [f64] {
        &self.floats
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn values(&self) -> &[JsValue] {
        &self.values
    }

    pub fn strs(&self) -> &[&str] {
        &self.strs
    }
}

static BYTES: [u8; 3] = [1, 2, 3];

#[wasm_bindgen]
pub fn static_option() -> Option<&'static [u8]> {
    Some(&BYTES)
}

#[wasm_bindgen]
pub fn static_result() -> Result<&'static [u8], JsError> {
    Ok(&BYTES)
}

#[wasm_bindgen]
pub fn leaked_mut() -> Option<&'static mut [u8]> {
    Some(Box::leak(Box::new([0u8; 3])))
}
