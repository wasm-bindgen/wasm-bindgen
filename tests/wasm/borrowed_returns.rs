//! Tests for `&[T]` and `&str` returns borrowed from `&self` / `&mut self` on
//! exported methods, and for how shared and `&mut` slices cross in an export's
//! return position.
//!
//! Coverage:
//! - in-place slices (`&[u8]`, `&[f64]`, `&[i64]`) and `&str`, from `&self`,
//!   `&mut self` and a getter, arrive in JS as fresh copies, not views of wasm
//!   memory
//! - freshness: a returned value is unchanged after Rust mutates or frees the
//!   object it was borrowed from
//! - empty slices and strings
//! - handle slices (`&[JsValue]`) keep the object's handles: JS sees the same
//!   objects on every call
//! - encoded slices (`&[&str]`, `&[String]`, `&[bool]`, `&[char]`), decoded
//!   from a fresh buffer
//! - freeing `self` during a borrowed-return call (via a JS callback,
//!   `MutSlice::drop`, or with an aliased `&self` argument) throws instead of
//!   reading freed memory
//! - `Option`, `Nullable`, `Result` and `Closure` returns of `&'static [u8]`
//!   stay zero-copy views, as before

use std::cell::Cell;
use wasm_bindgen::prelude::*;
use wasm_bindgen::Nullable;
use wasm_bindgen_test::*;

#[wasm_bindgen(module = "tests/wasm/borrowed_returns.js")]
extern "C" {
    fn js_in_place();
    fn js_fresh_after_mutation();
    fn js_fresh_after_free();
    fn js_empty();
    fn js_handles();
    fn js_encoded();
    fn js_freed_during_call();
    fn js_static_wrappers();
    fn js_mut_view();
}

#[wasm_bindgen]
#[derive(Clone, Copy)]
pub enum BorrowedColor {
    Red = 0,
    Green = 1,
    Blue = 2,
}

#[wasm_bindgen]
pub struct BorrowedReturns {
    bytes: Vec<u8>,
    floats: Vec<f64>,
    bigints: Vec<i64>,
    text: String,
    values: Vec<JsValue>,
    strs: Vec<&'static str>,
    strings: Vec<String>,
    flags: Vec<bool>,
    chars: Vec<char>,
    colors: Vec<BorrowedColor>,
}

macro_rules! impl_macro_borrowed_return {
    ($ret:ty) => {
        #[wasm_bindgen]
        impl BorrowedReturns {
            pub fn bytes_from_macro(&self) -> $ret {
                &self.bytes
            }
        }
    };
}

impl_macro_borrowed_return!(&[u8]);

#[wasm_bindgen]
impl BorrowedReturns {
    #[wasm_bindgen(constructor)]
    pub fn new() -> BorrowedReturns {
        BorrowedReturns {
            bytes: vec![1, 2, 3],
            floats: vec![1.5, 2.5],
            bigints: vec![-1, 0, 1],
            text: "hello".to_string(),
            values: vec![js_sys::Object::new().into(), JsValue::from("x")],
            strs: vec!["a", "bc"],
            strings: vec!["de".to_string(), "f".to_string()],
            flags: vec![true, false, true],
            chars: vec!['a', '🦀'],
            colors: vec![BorrowedColor::Red, BorrowedColor::Blue],
        }
    }

    pub fn empty() -> BorrowedReturns {
        BorrowedReturns {
            bytes: Vec::new(),
            floats: Vec::new(),
            bigints: Vec::new(),
            text: String::new(),
            values: Vec::new(),
            strs: Vec::new(),
            strings: Vec::new(),
            flags: Vec::new(),
            chars: Vec::new(),
            colors: Vec::new(),
        }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn floats(&self) -> &[f64] {
        &self.floats
    }

    pub fn bigints(&self) -> &[i64] {
        &self.bigints
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn text_mut(&mut self) -> &'_ str {
        self.text.push('!');
        &self.text
    }

    #[wasm_bindgen(getter)]
    pub fn bytes_getter(&self) -> &[u8] {
        &self.bytes
    }

    pub fn values(&self) -> &[JsValue] {
        &self.values
    }

    pub fn strs(&self) -> &[&str] {
        &self.strs
    }

    pub fn strings(&self) -> &[String] {
        &self.strings
    }

    pub fn flags(&self) -> &[bool] {
        &self.flags
    }

    pub fn chars(&self) -> &[char] {
        &self.chars
    }

    pub fn colors(&self) -> &[BorrowedColor] {
        &self.colors
    }

    #[allow(unused_parens)]
    pub fn bytes_paren(&self) -> (&[u8]) {
        &self.bytes
    }

    pub fn bytes_after_callback(&self, cb: &js_sys::Function) -> &[u8] {
        let _ = cb.call0(&JsValue::NULL);
        &self.bytes
    }

    pub fn bytes_mut_after_callback(&mut self, cb: &js_sys::Function) -> &[u8] {
        let _ = cb.call0(&JsValue::NULL);
        &self.bytes
    }

    pub fn bytes_with_mut_slice(&self, out: &mut [u8]) -> &[u8] {
        if let Some(first) = out.first_mut() {
            *first = 42;
        }
        &self.bytes
    }

    pub fn bytes_aliased(&self, _other: &BorrowedReturns, cb: &js_sys::Function) -> &[u8] {
        let _ = cb.call0(&JsValue::NULL);
        &self.bytes
    }

    pub fn call_while_borrowed(&self, cb: &js_sys::Function) {
        let _ = cb.call0(&JsValue::NULL);
    }

    pub fn overwrite(&mut self, byte: u8) {
        self.bytes.fill(byte);
        self.floats.fill(byte as f64);
        self.text = (byte as char).to_string().repeat(self.text.len());
    }

    /// Moves the data to new allocations, so the old ones are freed and may be
    /// reused.
    pub fn reallocate(&mut self) {
        self.bytes = vec![0; self.bytes.len()];
        self.text = "-".repeat(self.text.len());
    }
}

impl Default for BorrowedReturns {
    fn default() -> Self {
        Self::new()
    }
}

static STATIC_BYTES: [u8; 3] = [4, 5, 6];

#[wasm_bindgen]
pub fn borrowed_returns_option() -> Option<&'static [u8]> {
    Some(&STATIC_BYTES)
}

#[wasm_bindgen]
pub fn borrowed_returns_nullable() -> Nullable<&'static [u8]> {
    Nullable::Value(&STATIC_BYTES)
}

#[wasm_bindgen]
pub fn borrowed_returns_result() -> Result<&'static [u8], JsError> {
    Ok(&STATIC_BYTES)
}

#[wasm_bindgen]
pub fn borrowed_returns_closure() -> JsValue {
    let f: Closure<dyn Fn() -> &'static [u8]> = Closure::new(|| &STATIC_BYTES[..]);
    f.into_js_value()
}

thread_local! {
    static LEAKED: Cell<*mut [u8]> = Cell::new(Box::into_raw(Box::new([0u8; 3]) as Box<[u8]>));
}

/// A writable buffer Rust leaks and later reads back through
/// `borrowed_returns_leaked`.
#[wasm_bindgen]
pub fn borrowed_returns_mut_result() -> Result<&'static mut [u8], JsError> {
    Ok(LEAKED.with(|leaked| unsafe { &mut *leaked.get() }))
}

#[wasm_bindgen]
pub fn borrowed_returns_leaked() -> Vec<u8> {
    LEAKED.with(|leaked| unsafe { (*leaked.get()).to_vec() })
}

#[wasm_bindgen_test]
fn in_place() {
    js_in_place();
}

#[wasm_bindgen_test]
fn fresh_after_mutation() {
    js_fresh_after_mutation();
}

#[wasm_bindgen_test]
fn fresh_after_free() {
    js_fresh_after_free();
}

#[wasm_bindgen_test]
fn empty() {
    js_empty();
}

#[wasm_bindgen_test]
fn handles() {
    js_handles();
}

#[wasm_bindgen_test]
fn encoded() {
    js_encoded();
}

#[wasm_bindgen_test]
fn freed_during_call() {
    js_freed_during_call();
}

#[wasm_bindgen_test]
fn static_wrappers() {
    js_static_wrappers();
}

#[wasm_bindgen_test]
fn mut_view() {
    js_mut_view();
}
