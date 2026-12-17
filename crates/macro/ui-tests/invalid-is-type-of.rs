use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: any } |)]
    type NoAlternative;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = Foo. & { a: any })]
    type NoPathSegment;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = class & { a: any })]
    type KeywordClass;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: any } | b::C)]
    type RustPath;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = string | { a: any })]
    type TypeAsClass;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: any } & Foo)]
    type NoClass;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: any } | Foo { b: any })]
    type NoAnd;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: any }[])]
    type ArrayOfObjects;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a, b = 1])]
    type Brackets;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: any b: any })]
    type NoSeparator;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: any, 1: any })]
    type NoName;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: any, b })]
    type NoType;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: any, b.c: any })]
    type NestedProperty;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: any, b = 1 })]
    type NotAType;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: })]
    type NoMember;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: "b" | })]
    type NoUnionMember;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: -"b" })]
    type NegativeString;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: 1u8 })]
    type Suffix;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: 1e999 })]
    type NotFinite;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: "b" | any })]
    type AnyInUnion;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { r#type: any })]
    type RawName;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: r"b" })]
    type RawString;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: { b: any } })]
    type NestedObject;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: ["b"] })]
    type Tuple;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: ("b" | "c") })]
    type Parentheses;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: "b" & "c" })]
    type Intersection;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: "b"[] })]
    type ArrayOfLiterals;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: any, readonly b: any })]
    type Readonly;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: object })]
    type ObjectType;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: function })]
    type FunctionType;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: string | symbol })]
    type SymbolType;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: never })]
    type NeverType;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: class })]
    type KeywordType;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: b::C })]
    type RustPathType;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: b. })]
    type NoTypeSegment;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: r#string })]
    type RawType;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: string[] })]
    type ArrayOfStrings;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: string | Foo[] })]
    type ArrayOfClass;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: any[1] })]
    type ArrayLength;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: Array<string> })]
    type TypeArguments;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: readonly string[] })]
    type ReadonlyArray;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: string & Foo })]
    type TypeIntersection;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: unknown | string })]
    type UnknownInUnion;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a: string = "b" })]
    type TypeAndLiteral;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = { a?: "b" })]
    type Optional;
}

fn main() {}
