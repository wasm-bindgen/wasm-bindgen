// Every sequence crosses by its element's own ABI: in place for numbers and
// handles, and otherwise as a buffer of each element's ABI.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    pub type Foo;

    fn take_opt_foos(v: Vec<Option<Foo>>);
    fn give_opt_foos() -> Vec<Option<Foo>>;
    fn take_opt_bytes(v: Vec<Option<u8>>);
    fn give_opt_bytes() -> Vec<Option<u8>>;
    fn take_borrowed_closures(v: &[Closure<dyn Fn()>]);
}

#[wasm_bindgen]
pub fn opt_foos(v: Vec<Option<Foo>>) -> Vec<Option<Foo>> {
    v
}

#[wasm_bindgen]
pub fn opt_bytes(v: Vec<Option<u8>>) -> Vec<Option<u8>> {
    v
}

#[wasm_bindgen]
pub fn wide(v: Vec<u128>) -> Vec<u128> {
    v
}

#[wasm_bindgen]
pub fn imports() {
    take_opt_foos(give_opt_foos());
    take_opt_bytes(give_opt_bytes());
    // A closure's handle is in place, but `&Closure` crosses as its ABI, so
    // the slice is a buffer JS decodes and frees.
    take_borrowed_closures(&[Closure::new(|| {})]);
}

#[wasm_bindgen]
pub fn nested(v: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    v
}

#[wasm_bindgen]
pub fn give_nested_strings() -> Vec<Vec<String>> {
    vec![vec!["a".to_string()]]
}
