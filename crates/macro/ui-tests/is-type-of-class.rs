use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Exported;

pub struct Plain;

#[wasm_bindgen]
extern "C" {
    type Imported;

    #[wasm_bindgen(is_type_of = Exported & {})]
    type OfExported;

    #[wasm_bindgen(is_type_of = Imported | JsValue & { a: 1 })]
    type OfJsValue;

    #[wasm_bindgen(is_type_of = { a: 1 } | self::Plain | u32)]
    type OfPlain;

    #[wasm_bindgen(is_type_of = Missing & { a: 1 })]
    type OfMissing;

    #[wasm_bindgen(is_type_of = js_sys::Missing | Imported)]
    type OfMissingPath;
}

fn main() {}
