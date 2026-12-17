use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a] |)]
    type NoAlternative;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = Foo.[a])]
    type NoPathSegment;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = class[a])]
    type KeywordClass;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a] | b::C)]
    type RustPath;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a b])]
    type NoComma;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [1])]
    type NoName;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a.b])]
    type NestedProperty;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a == 1])]
    type NotStrict;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = TABLE[0])]
    type Index;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a = ])]
    type NoLiteral;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a = b])]
    type NotALiteral;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a = -"b"])]
    type NegativeString;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a = 1u8])]
    type Suffix;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a = 1e999])]
    type NotFinite;
}

fn main() {}
