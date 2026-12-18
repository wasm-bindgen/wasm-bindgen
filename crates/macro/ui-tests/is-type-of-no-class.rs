use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    type Imported;

    // A type whose own `is_type_of` is a test in JS is of no class.
    #[wasm_bindgen(is_type_of = { kind: "circle" })]
    type Circle;

    #[wasm_bindgen(is_type_of = Circle & { radius: any })]
    type Sized;

    #[wasm_bindgen(is_type_of = Imported | self::Circle)]
    type ImportedOrCircle;
}

fn main() {}
