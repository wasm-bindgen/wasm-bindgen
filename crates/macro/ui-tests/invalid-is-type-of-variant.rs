use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub enum Literal {
    #[wasm_bindgen(is_type_of = [a])]
    A = "a",
    B(JsValue),
}

#[wasm_bindgen]
pub enum StringEnum {
    #[wasm_bindgen(is_type_of = [a])]
    A = "a",
    B = "b",
}

#[wasm_bindgen]
pub enum CStyle {
    #[wasm_bindgen(is_type_of = [a])]
    A = 1,
    B = 2,
}

#[wasm_bindgen(fallback)]
pub enum Fallback {
    #[wasm_bindgen(is_type_of = [a])]
    A(JsValue),
    B = "b",
    #[wasm_bindgen(is_type_of = [c])]
    C(JsValue),
    D = "d",
}

#[wasm_bindgen]
pub enum NoKind {
    #[wasm_bindgen(is_type_of = [a: ])]
    A(JsValue),
    B(String),
}

#[wasm_bindgen]
pub enum Twice {
    #[wasm_bindgen(is_type_of = [a], is_type_of = [b])]
    A(JsValue),
    B(String),
}

#[wasm_bindgen]
pub enum TwiceApart {
    #[wasm_bindgen(is_type_of = [a])]
    #[wasm_bindgen(is_type_of = [b])]
    A(JsValue),
    B(String),
}

#[wasm_bindgen]
pub enum NoComma {
    #[wasm_bindgen(is_type_of = [a] skip)]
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
