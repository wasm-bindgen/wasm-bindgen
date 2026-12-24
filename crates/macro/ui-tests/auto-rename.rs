use wasm_bindgen::prelude::*;

#[wasm_bindgen(auto_rename)]
extern "C" {
    #[wasm_bindgen(auto_rename)]
    fn imported_function();
}

#[wasm_bindgen(auto_rename)]
pub struct Foo {
    #[wasm_bindgen(auto_rename)]
    pub some_field: u32,
}

#[wasm_bindgen(auto_rename)]
impl Foo {
    #[wasm_bindgen(auto_rename)]
    pub fn some_method(&self) {}
}

#[wasm_bindgen(auto_rename)]
pub enum Bar {
    A,
}

#[wasm_bindgen(auto_rename)]
extern "C" {
    type NoFunctions;
}

#[wasm_bindgen(auto_rename)]
pub struct TupleStruct(pub u32);

#[wasm_bindgen(auto_rename, js_name = explicit_name)]
pub fn renamed_by_hand() {}

#[wasm_bindgen(auto_rename)]
extern "C" {
    type SomeType;
    #[wasm_bindgen(method, setter)]
    fn setter_without_prefix(this: &SomeType, value: u32);
}

fn main() {}
