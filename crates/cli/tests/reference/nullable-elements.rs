// DEPENDENCY: js-sys = { path = '{root}/crates/js-sys' }

// `Option<T>` and `Nullable<T>` as borrowed sequence elements: a borrowed
// slice encodes `Option<T>`'s ABI per element.

use js_sys::JsString;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    fn opt_f64s(v: &[Option<f64>]);
    fn nullable_strings(v: &[Nullable<String>]);
    fn nullable_js_strings(v: &[Nullable<JsString>]);
}

#[wasm_bindgen]
pub fn use_imports() {
    opt_f64s(&[Some(1.0), None]);
    nullable_strings(&[Nullable::Null]);
    nullable_js_strings(&[Nullable::Null]);
}
