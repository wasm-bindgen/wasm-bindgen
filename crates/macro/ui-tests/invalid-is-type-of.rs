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

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a: ])]
    type NoKind;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a: 1])]
    type NumberKind;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a: "string"])]
    type StringKind;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a: null])]
    type NullKind;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a: true])]
    type BooleanKind;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a: object])]
    type ObjectKind;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a: function])]
    type FunctionKind;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a: symbol])]
    type SymbolKind;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a: string, b: r#undefined])]
    type UndefinedKind;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a: class])]
    type KeywordKind;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a: b::C])]
    type RustPathKind;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a: b.])]
    type NoKindSegment;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a: string | number])]
    type KindAlternatives;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a: B[c]])]
    type NestedKind;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a: string = "b"])]
    type KindAndLiteral;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = [a:: string])]
    type TwoColons;
}

fn main() {}
