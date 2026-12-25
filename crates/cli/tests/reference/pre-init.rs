// FLAGS: --target=web --experimental-pre-init init --experimental-pre-init-snapshot

// The exports the snapshot runner uses must not reach the generated types or
// keep otherwise dead globals in the output.

use std::sync::OnceLock;
use wasm_bindgen::prelude::*;

static SQUARES: OnceLock<Vec<u32>> = OnceLock::new();

#[no_mangle]
pub extern "C" fn init() {
    SQUARES.get_or_init(|| (0..16).map(|i| i * i).collect());
}

#[wasm_bindgen]
pub fn square(i: usize) -> u32 {
    SQUARES.get().map(|s| s[i]).unwrap_or(0)
}
