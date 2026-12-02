//! A 2-tuple crosses as a JS array `[a, b]`: a bare one through the cell it
//! spills to, a sequence of them as inline cells, each in both directions.

use wasm_bindgen::prelude::*;
use wasm_bindgen_test::*;

#[wasm_bindgen(module = "tests/wasm/tuples.js")]
extern "C" {
    fn js_exports();
    fn js_rejects_wrong_arrays();
    fn js_swap(p: (u32, String)) -> (String, u32);
    fn js_nested(p: (u32, (f64, u32))) -> (u32, (f64, u32));
    fn js_scale(v: Vec<(String, f64)>) -> Vec<(String, f64)>;
}

#[wasm_bindgen]
pub fn tuple_pair(p: (u32, String)) -> (u32, String) {
    (p.0 + 1, p.1 + "!")
}

#[wasm_bindgen]
pub fn tuple_padded(v: Vec<(String, f64)>) -> Vec<(String, f64)> {
    v.into_iter()
        .map(|(s, f)| (s.to_uppercase(), f * 2.0))
        .collect()
}

#[wasm_bindgen]
pub fn tuple_nested(p: (u32, (f64, u32))) -> (u32, (f64, u32)) {
    (p.1 .1, (p.1 .0 + 0.5, p.0))
}

#[wasm_bindgen]
pub fn tuple_fallible(ok: bool) -> Result<(u32, u32), JsError> {
    if ok {
        Ok((1, u32::MAX))
    } else {
        Err(JsError::new("no pair"))
    }
}

#[wasm_bindgen_test]
fn exports() {
    js_exports();
}

#[wasm_bindgen_test]
fn rejects_wrong_arrays() {
    js_rejects_wrong_arrays();
}

#[wasm_bindgen_test]
fn imports() {
    assert_eq!(js_swap((7, "ü🌍".into())), ("ü🌍".to_string(), 7));
    assert_eq!(js_nested((1, (2.5, u32::MAX))), (u32::MAX, (3.0, 1)));
    assert_eq!(
        js_scale(vec![
            ("a".into(), 1.5),
            (String::new(), -0.0),
            ("ü".into(), f64::MAX)
        ]),
        vec![
            ("a!".to_string(), 3.0),
            ("!".to_string(), -0.0),
            ("ü!".to_string(), f64::INFINITY)
        ]
    );
    assert_eq!(js_scale(Vec::new()), Vec::new());
}
