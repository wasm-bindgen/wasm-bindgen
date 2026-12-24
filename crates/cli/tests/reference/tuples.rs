// Reference test for tuples, which cross as a JS array of their parts. A bare
// tuple spills to one cell that crosses as its address; a sequence or another
// tuple holds the cell inline, the `#[repr(C)]` record of its parts' cells.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn pair(p: (u32, String)) -> (u32, String) {
    p
}

#[wasm_bindgen]
pub fn single(p: (f64,)) -> (f64,) {
    p
}

#[wasm_bindgen]
pub fn triple(p: (u8, f64, bool)) -> (u8, f64, bool) {
    p
}

#[wasm_bindgen]
pub fn padded(v: Vec<(String, f64)>) -> Vec<(String, f64)> {
    v
}

#[wasm_bindgen]
pub fn nested(p: (u32, (f64, u32))) -> (u32, (f64, u32)) {
    p
}

#[wasm_bindgen]
pub fn tree(p: (u32, Vec<(String, (f64, u8))>)) -> (u32, Vec<(String, (f64, u8))>) {
    p
}

#[wasm_bindgen]
pub fn optional(p: Option<(u32, String)>) -> Option<(u32, String)> {
    p
}

#[wasm_bindgen]
pub fn optional_part(p: (u32, Option<(f64, f64)>)) -> (u32, Option<(f64, f64)>) {
    p
}

#[wasm_bindgen]
pub fn fallible(ok: bool) -> Result<(u32, u32), JsError> {
    if ok {
        Ok((1, 2))
    } else {
        Err(JsError::new("no pair"))
    }
}

#[wasm_bindgen]
extern "C" {
    fn give_pair(p: (u32, String));
    fn take_pair() -> (u32, String);
    fn lend_parts(p: (&str, &JsValue));
    fn lend_tuple(p: &(String, JsValue), all: &[(String, u32)], maybe: Option<&(String, u32)>);
}

#[wasm_bindgen]
pub fn call_imports() {
    give_pair(take_pair());
    lend_parts(("a", &JsValue::NULL));
    let pair = (String::from("a"), 1);
    lend_tuple(&(String::from("a"), JsValue::NULL), &[], Some(&pair));
}
