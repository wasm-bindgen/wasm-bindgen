use wasm_bindgen::prelude::*;
use wasm_bindgen::ExportedClass;

// `ExportedClass::js_class()` is the class a struct is exported as: the
// import behind it returns the class's own identifier, also for a class
// renamed with `js_name` or held in a `js_namespace`. A struct whose class
// is never asked for has no such import.

#[wasm_bindgen]
pub struct Plain {}

#[wasm_bindgen(js_name = "Renamed")]
pub struct RustRenamed {}

#[wasm_bindgen(js_namespace = shapes)]
pub struct Square {}

#[wasm_bindgen]
pub struct Unused {}

#[wasm_bindgen]
pub fn plain_class() -> JsValue {
    Plain::js_class()
}

#[wasm_bindgen]
pub fn renamed_class() -> JsValue {
    RustRenamed::js_class()
}

#[wasm_bindgen]
pub fn square_class() -> JsValue {
    Square::js_class()
}
