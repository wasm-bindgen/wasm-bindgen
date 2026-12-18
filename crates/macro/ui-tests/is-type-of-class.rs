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

    // The type of a property is read as the class of an alternative is.
    #[wasm_bindgen(is_type_of = { a: Exported })]
    type HoldsExported;

    #[wasm_bindgen(is_type_of = Imported & { a: string | JsValue, b: self::Plain | u32 })]
    type HoldsJsValue;

    #[wasm_bindgen(is_type_of = { a: Imported | Missing } | { b: js_sys::Missing })]
    type HoldsMissing;

    #[wasm_bindgen(is_type_of = { a: String })]
    type HoldsString;
}

// The test of a variant of a dynamic union reads its classes the same way.
#[wasm_bindgen]
pub enum Union {
    #[wasm_bindgen(is_type_of = Exported & {} | { a: Plain })]
    A(JsValue),
    #[wasm_bindgen(is_type_of = Imported | Missing)]
    B(JsValue),
    C(String),
}

fn main() {}
