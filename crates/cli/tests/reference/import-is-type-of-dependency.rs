// DEPENDENCY: is-type-of-local = { path = '{root}/crates/cli/tests/reference/crates/is-type-of-local' }
// DEPENDENCY: is-type-of-inline = { path = '{root}/crates/cli/tests/reference/crates/is-type-of-inline' }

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
}

#[wasm_bindgen]
pub fn test(value: &JsValue) -> u32 {
    value.has_type::<Square>() as u32 + value.has_type::<AnyToken>() as u32
}
