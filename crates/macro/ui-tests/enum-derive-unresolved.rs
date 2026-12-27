use wasm_bindgen::prelude::wasm_bindgen;

// See `struct-derive-unresolved.rs`: enums with `#[cfg]`s on their variants are
// expanded in a derive too.
#[wasm_bindgen]
#[__wasm_bindgen_retried]
pub enum Foo {
    #[cfg(all())]
    A,
    B,
}

fn main() {}
