//! A class of an `is_type_of` test in JS is the path of an imported type,
//! which is read on every target: of this crate or of another, with type
//! arguments or without, through an alias, and named as a type of TypeScript
//! is where it is a path.

use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "shapes")]
extern "C" {
    pub type Shape;
    pub type Polygon<T>;
    #[allow(non_camel_case_types)]
    pub type string;

    #[wasm_bindgen(is_type_of = Shape & { sides: 4 })]
    pub type Square;

    #[wasm_bindgen(is_type_of = Polygon | Polygon<JsValue> & {} | self::Polygon<js_sys::Number>)]
    pub type AnyPolygon;

    #[wasm_bindgen(is_type_of = self::string & {} | string<> | crate::string)]
    pub type AnyString;

    // The type of a property is a class the same way, and a word of
    // TypeScript where it is one alone.
    #[wasm_bindgen(is_type_of = { a: Shape, b: Polygon<JsValue> | self::Polygon | string })]
    pub type OfShapes;

    #[wasm_bindgen(is_type_of = { a: string, b: self::string | crate::string | string<> })]
    pub type OfStrings;
}

pub type Figure = Shape;

pub mod inner {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = "export class Shape {}")]
    extern "C" {
        pub type Shape;
    }

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(is_type_of = Shape | super::Shape | super::Figure & { sides: 4 })]
        pub type AnyShape;

        #[wasm_bindgen(is_type_of = js_sys::Date | ::js_sys::Array<js_sys::JsString> & { length: 0 })]
        pub type DateOrEmpty;

        // A type of a Rust function of its own is of its class all the same.
        #[wasm_bindgen(is_type_of = JsValue::is_object)]
        pub type Checked;

        #[wasm_bindgen(is_type_of = Checked & {})]
        pub type OfChecked;

        // And so is one of a test in JS of its own, which may name itself.
        #[wasm_bindgen(is_type_of = Tested & { kind: "tested" })]
        pub type Tested;

        #[wasm_bindgen(is_type_of = Tested | OfChecked & {})]
        pub type OfTested;

        #[wasm_bindgen(
            is_type_of = { a: Shape | super::Shape, b: super::Figure | Checked }
                | { c: js_sys::Date | ::js_sys::Array<js_sys::JsString> | any[] }
                | { d: Tested | OfTested }
        )]
        pub type OfAll;
    }

    // The test of a variant reads a path where the enum is written.
    #[wasm_bindgen]
    pub enum AnyOf {
        #[wasm_bindgen(is_type_of = Shape & {} | { a: super::Shape })]
        Inner(Shape),
        #[wasm_bindgen(is_type_of = js_sys::Date | super::Figure & { sides: 4 })]
        Dated(JsValue),
        #[wasm_bindgen(is_type_of = { a: Checked | super::Polygon<JsValue> | crate::string } | Tested)]
        Holds(JsValue),
        Other(String),
    }
}

fn main() {}
