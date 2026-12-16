// A lent sequence lends each element, and a reference lends as itself, so
// what it holds may be borrowed in turn.
// Only the `&[u8]` argument itself is a view: a slice that a sequence holds,
// or that is behind a second reference, is a copy, with nothing of Rust's
// freed but the buffers that encode a sequence.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    fn bytes(v: &[u8]);
    fn ref_bytes(v: &&[u8]);
    fn opt_ref_bytes(v: Option<&&[u8]>);
    fn ref_opt_bytes(v: &Option<&[u8]>);
    fn byte_slices(v: &[&[u8]]);
    fn string_slices(v: &[&[String]]);
    fn opt_values(v: &[Option<&JsValue>]);
}

#[wasm_bindgen]
pub fn use_imports(value: &JsValue) {
    let strings = vec![String::from("a")];
    bytes(&[1]);
    ref_bytes(&&[1][..]);
    opt_ref_bytes(None);
    ref_opt_bytes(&None);
    byte_slices(&[&[1], &[]]);
    string_slices(&[&strings, &[]]);
    opt_values(&[Some(value), None]);
}
