// Reference test for 2-tuples, which cross as a JS array `[a, b]`. A bare
// tuple spills to one cell that crosses as its address; a sequence of tuples
// holds the cells inline, each the `#[repr(C)]` record of its parts' cells.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn pair(p: (u32, String)) -> (u32, String) {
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
}

#[wasm_bindgen]
pub fn call_imports() {
    give_pair(take_pair());
}
