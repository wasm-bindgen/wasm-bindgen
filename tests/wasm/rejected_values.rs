//! A value JS passes that its glue rejects leaves every other value of the
//! call with JS and keeps the shadow stack balanced.

use wasm_bindgen::prelude::*;
use wasm_bindgen_test::*;

use core::sync::atomic::{AtomicU32, Ordering};

static LIVE: AtomicU32 = AtomicU32::new(0);

#[wasm_bindgen]
pub struct Kept(u32);

#[wasm_bindgen]
impl Kept {
    #[wasm_bindgen(constructor)]
    pub fn new(value: u32) -> Kept {
        LIVE.fetch_add(1, Ordering::Relaxed);
        Kept(value)
    }

    #[wasm_bindgen(getter)]
    pub fn value(&self) -> u32 {
        self.0
    }

    #[wasm_bindgen(js_name = liveCount)]
    pub fn live_count() -> u32 {
        LIVE.load(Ordering::Relaxed)
    }

    pub fn merge(self, _other: Kept) -> String {
        String::new()
    }

    #[wasm_bindgen(js_name = mergeMaybe)]
    pub fn merge_maybe(self, _other: Option<Kept>) -> String {
        String::new()
    }

    /// How many instances it was given.
    pub fn eat(self, _other: Kept, third: Option<Kept>) -> u32 {
        2 + third.is_some() as u32
    }

    pub fn label(&self, _other: &Kept) -> String {
        String::new()
    }
}

impl Drop for Kept {
    fn drop(&mut self) {
        LIVE.fetch_sub(1, Ordering::Relaxed);
    }
}

#[wasm_bindgen]
pub fn rejected_point_then_point(_a: Kept, _b: Kept) {}

#[wasm_bindgen]
pub fn rejected_point_then_maybe_point(_a: Kept, _b: Option<Kept>) {}

#[wasm_bindgen]
pub fn rejected_point_then_string(_a: Kept, _b: String) {}

#[wasm_bindgen]
pub fn rejected_point_then_char(_a: Kept, _b: char) {}

/// Where the shadow stack is, by a frame of the same size each call.
#[wasm_bindgen]
pub fn rejected_stack() -> u32 {
    let frame = [0u8; 64];
    core::hint::black_box(frame.as_ptr()) as u32
}

#[wasm_bindgen(module = "tests/wasm/rejected_values.js")]
extern "C" {
    #[wasm_bindgen(js_name = rejectedArguments)]
    fn rejected_arguments();
    #[wasm_bindgen(js_name = rejectedKeepsTheStack)]
    fn rejected_keeps_the_stack();
    #[wasm_bindgen(js_name = rejectedMoved)]
    fn rejected_moved();
}

#[wasm_bindgen_test]
fn arguments() {
    rejected_arguments();
}

#[wasm_bindgen_test]
fn arguments_keep_the_stack() {
    rejected_keeps_the_stack();
}

#[wasm_bindgen_test]
fn arguments_moved() {
    rejected_moved();
}
