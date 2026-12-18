//! A property of an `is_type_of` test in JS is named by any word, first in
//! its object type or not: a keyword of Rust or of JS, and what is a literal
//! or a type where it is no name.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { true: any })]
    pub type True;

    #[wasm_bindgen(is_type_of = { false: 1 })]
    pub type False;

    #[wasm_bindgen(is_type_of = { null: any })]
    pub type Null;

    #[wasm_bindgen(is_type_of = { type: "a" } | { self: any } | { fn: any } | { in: 1 })]
    pub type Keywords;

    #[wasm_bindgen(is_type_of = { move: any, class: any } | { _: any } | { readonly: any })]
    pub type Words;

    #[wasm_bindgen(is_type_of = { any: any, unknown: unknown } | { undefined: null })]
    pub type Types;

    #[wasm_bindgen(is_type_of = js_sys::Error & { true: any, false: false })]
    pub type OfClass;

    #[wasm_bindgen(is_type_of = { a: any, true: true, null: 1 })]
    pub type Later;

    // And one alone is a property that only has to be there.
    #[wasm_bindgen(is_type_of = { true } | { type, fn; "content-type" } | { any, a: 1 })]
    pub type Alone;
}

// A word that is a modifier in TypeScript is a class, where it is the name
// of an imported type, and the start of the path of one.
#[allow(non_camel_case_types)]
pub mod readonly {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        pub type readonly;
        pub type Foo;

        #[wasm_bindgen(is_type_of = readonly & { a: readonly, b: self::Foo | string })]
        pub type Readonly;
    }
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = readonly::Foo & {} | { a: any[] | readonly::readonly })]
    pub type ReadonlyPath;
}

#[wasm_bindgen]
pub enum Union {
    #[wasm_bindgen(is_type_of = { true: any })]
    True(JsValue),
    #[wasm_bindgen(is_type_of = { false: 1 } | { null })]
    False(JsValue),
    Other(JsValue),
}

fn main() {}
