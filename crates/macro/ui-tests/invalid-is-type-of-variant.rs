use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub enum Literal {
    #[wasm_bindgen(is_type_of = { a: any })]
    A = "a",
    B(JsValue),
}

#[wasm_bindgen]
pub enum StringEnum {
    #[wasm_bindgen(is_type_of = { a: any })]
    A = "a",
    B = "b",
}

#[wasm_bindgen]
pub enum CStyle {
    #[wasm_bindgen(is_type_of = { a: any })]
    A = 1,
    B = 2,
}

#[wasm_bindgen(fallback)]
pub enum Fallback {
    #[wasm_bindgen(is_type_of = { a: any })]
    A(JsValue),
    B = "b",
    #[wasm_bindgen(is_type_of = { c: any })]
    C(JsValue),
    D = "d",
}

#[wasm_bindgen]
pub enum NoType {
    #[wasm_bindgen(is_type_of = { a: string | })]
    A(JsValue),
    B(String),
}

#[wasm_bindgen]
pub enum Twice {
    #[wasm_bindgen(is_type_of = { a: any }, is_type_of = { b: any })]
    A(JsValue),
    B(String),
}

#[wasm_bindgen]
pub enum TwiceApart {
    #[wasm_bindgen(is_type_of = { a: any })]
    #[wasm_bindgen(is_type_of = { b: any })]
    A(JsValue),
    B(String),
}

#[wasm_bindgen]
pub enum Brackets {
    #[wasm_bindgen(is_type_of = [a])]
    A(JsValue),
    B(String),
}

#[wasm_bindgen]
pub enum NoComma {
    #[wasm_bindgen(is_type_of = { a: any } skip)]
    A(JsValue),
    B(String),
}

// A `cfg_attr` is applied where this macro doesn't see, so an `is_type_of`
// in one would go unread.
#[wasm_bindgen]
pub enum CfgAttr {
    #[cfg_attr(all(), wasm_bindgen(is_type_of = { a: any }))]
    A(JsValue),
    B(String),
}

#[wasm_bindgen]
pub enum CfgAttrNested {
    #[cfg_attr(all(), doc = "a", cfg_attr(all(), wasm_bindgen(js_name = "a", is_type_of = { a: !!! })))]
    A(JsValue),
    B(String),
}

// Any other attribute on a variant of a C-style enum is for rustc to reject,
// as it was.
#[wasm_bindgen]
pub enum CStyleOther {
    #[wasm_bindgen(js_name = "a")]
    A = 1,
    B = 2,
}

fn main() {}
