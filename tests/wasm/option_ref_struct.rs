use wasm_bindgen::prelude::*;
use wasm_bindgen::Nullable;
use wasm_bindgen_test::*;

#[wasm_bindgen(module = "tests/wasm/option_ref_struct.js")]
extern "C" {
    fn js_option_ref_struct();
    async fn js_option_ref_struct_async();
}

#[wasm_bindgen]
pub struct OptionRefStruct {
    value: u32,
}

#[wasm_bindgen]
impl OptionRefStruct {
    #[wasm_bindgen(constructor)]
    pub fn new(value: u32) -> OptionRefStruct {
        OptionRefStruct { value }
    }

    pub fn value(&self) -> u32 {
        self.value
    }

    pub fn set_value(&mut self, value: u32) {
        self.value = value;
    }

    pub fn sum(&self, other: Option<&OptionRefStruct>) -> u32 {
        self.value + other.map_or(0, |o| o.value)
    }
}

#[wasm_bindgen]
pub fn option_ref_value(value: Option<&OptionRefStruct>) -> Option<u32> {
    value.map(|s| s.value)
}

#[wasm_bindgen]
pub fn nullable_ref_value(value: Nullable<&OptionRefStruct>) -> Nullable<u32> {
    value.map(|s| s.value)
}

fn describe(value: Nullable<Option<&OptionRefStruct>>) -> String {
    match value {
        Nullable::Null => "null".into(),
        Nullable::Value(None) => "none".into(),
        Nullable::Value(Some(s)) => s.value.to_string(),
    }
}

#[wasm_bindgen]
pub fn nullable_option_ref_value(value: Nullable<Option<&OptionRefStruct>>) -> String {
    describe(value)
}

/// Calls `f` while `value` is borrowed.
#[wasm_bindgen]
pub fn option_ref_during_call(value: Option<&OptionRefStruct>, f: &js_sys::Function) -> u32 {
    f.call0(&JsValue::UNDEFINED).unwrap();
    value.map_or(0, |s| s.value)
}

#[wasm_bindgen]
pub fn option_ref_and_mut(_: Option<&OptionRefStruct>, _: &mut OptionRefStruct) {}

#[wasm_bindgen]
pub fn option_ref_and_owned(_: OptionRefStruct, _: Option<&OptionRefStruct>) {}

#[wasm_bindgen]
pub async fn option_ref_value_async(value: Option<&OptionRefStruct>) -> Option<u32> {
    value.map(|s| s.value)
}

#[wasm_bindgen]
pub async fn nullable_option_ref_value_async(value: Nullable<Option<&OptionRefStruct>>) -> String {
    describe(value)
}

#[wasm_bindgen_test]
fn option_ref_struct() {
    js_option_ref_struct();
}

#[wasm_bindgen_test]
async fn option_ref_struct_async() {
    js_option_ref_struct_async().await;
}
