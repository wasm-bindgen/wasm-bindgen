// DEPENDENCY: is-type-of-local = { path = '{root}/crates/cli/tests/reference/crates/is-type-of-local' }
// DEPENDENCY: is-type-of-inline = { path = '{root}/crates/cli/tests/reference/crates/is-type-of-inline' }
// DEPENDENCY: is-type-of-member = { path = '{root}/crates/cli/tests/reference/crates/is-type-of-member' }
// DEPENDENCY: is-type-of-variant = { path = '{root}/crates/cli/tests/reference/crates/is-type-of-variant' }

// Classes of crates that nothing else is used of: a crate is one object file
// here, which is linked, and so has its JS written, for the test alone.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    // A class of a local file of its crate.
    #[wasm_bindgen(is_type_of = is_type_of_local::Shape & { sides: 4 })]
    pub type Square;

    // A class of an `inline_js` of its crate.
    #[wasm_bindgen(is_type_of = is_type_of_inline::Token & {})]
    pub type AnyToken;

    // A class that is the type of a property.
    #[wasm_bindgen(is_type_of = { label: is_type_of_member::Label | string })]
    pub type Labelled;
}

// A class of the test of a variant.
#[wasm_bindgen]
pub enum Drawn {
    #[wasm_bindgen(is_type_of = is_type_of_variant::Frame & {})]
    Frame(JsValue),
    Other(JsValue),
}

#[wasm_bindgen]
pub fn read(value: Drawn) -> bool {
    matches!(value, Drawn::Frame(_))
}

#[wasm_bindgen]
pub fn test(value: &JsValue) -> u32 {
    value.has_type::<Square>() as u32
        + value.has_type::<AnyToken>() as u32
        + value.has_type::<Labelled>() as u32
}
