use js_sys::{Uint8Array, WebAssembly};
use wasm_bindgen::prelude::*;
use wasm_bindgen_test::*;

#[wasm_bindgen(module = "tests/wasm/api.js")]
extern "C" {
    fn js_works();
    fn js_eq_works();
    fn assert_null(v: JsValue);
    fn debug_values() -> JsValue;
    fn assert_function_table(a: JsValue, b: usize);
    fn assert_instance(a: JsValue, b: JsValue);
}

#[wasm_bindgen_test]
fn works() {
    js_works();
}

#[wasm_bindgen]
pub fn api_foo() -> JsValue {
    JsValue::from("foo")
}

#[wasm_bindgen]
pub fn api_bar(s: &str) -> JsValue {
    JsValue::from(s)
}

#[wasm_bindgen]
pub fn api_baz() -> JsValue {
    JsValue::from(1.0)
}

#[wasm_bindgen]
pub fn api_baz2(a: &JsValue, b: &JsValue) {
    assert_eq!(a.as_f64(), Some(2.0));
    assert_eq!(b.as_f64(), None);
}

#[wasm_bindgen]
pub fn api_js_null() -> JsValue {
    JsValue::null()
}

#[wasm_bindgen]
pub fn api_js_undefined() -> JsValue {
    JsValue::undefined()
}

#[wasm_bindgen]
pub fn api_test_is_null_undefined(a: &JsValue, b: &JsValue, c: &JsValue) {
    assert!(a.is_null());
    assert!(!a.is_undefined());

    assert!(!b.is_null());
    assert!(b.is_undefined());

    assert!(!c.is_null());
    assert!(!c.is_undefined());
}

#[wasm_bindgen]
pub fn api_test_is_null_or_undefined(a: &JsValue, b: &JsValue, c: &JsValue) {
    // a is null
    assert!(a.is_null_or_undefined());
    // b is undefined
    assert!(b.is_null_or_undefined());
    // c is neither null nor undefined
    assert!(!c.is_null_or_undefined());
}

#[wasm_bindgen]
pub fn api_test_if_defined(a: &JsValue, b: &JsValue, c: &JsValue) -> JsValue {
    // Test with null value - should return None
    let result_null = if a.is_null_or_undefined() {
        None
    } else {
        Some(a.clone())
    };
    assert_eq!(result_null, None);

    // Test with undefined value - should return None
    let result_undefined = if b.is_null_or_undefined() {
        None
    } else {
        Some(b.clone())
    };
    assert_eq!(result_undefined, None);

    // Test with defined value - should return Some(JsValue)
    let result_defined = if c.is_null_or_undefined() {
        None
    } else {
        Some(c.clone())
    };
    assert!(result_defined.is_some());
    assert_eq!(result_defined.unwrap(), *c);

    // Test chaining with local variable logic and map
    let chained_result = if c.is_null_or_undefined() {
        None
    } else {
        Some(c.clone())
    }
    .and_then(|v| v.as_string())
    .unwrap_or_else(|| "default".to_string());

    JsValue::from_str(&chained_result)
}

#[wasm_bindgen]
pub fn api_get_true() -> JsValue {
    JsValue::from(true)
}

#[wasm_bindgen]
pub fn api_get_false() -> JsValue {
    JsValue::from(false)
}

#[wasm_bindgen]
pub fn api_test_bool(a: &JsValue, b: &JsValue, c: &JsValue) {
    assert_eq!(a.as_bool(), Some(true));
    assert_eq!(format!("{:?}", a), "JsValue(true)");
    assert_eq!(b.as_bool(), Some(false));
    assert_eq!(c.as_bool(), None);
}

#[wasm_bindgen]
pub fn api_mk_symbol() -> JsValue {
    let a = JsValue::symbol(None);
    assert!(a.is_symbol());
    assert_eq!(format!("{:?}", a), "JsValue(Symbol)");
    a
}

#[wasm_bindgen]
pub fn api_mk_symbol2(s: &str) -> JsValue {
    let a = JsValue::symbol(Some(s));
    assert!(a.is_symbol());
    a
}

#[wasm_bindgen]
pub fn api_assert_symbols(a: &JsValue, b: &JsValue) {
    assert!(a.is_symbol());
    assert!(!b.is_symbol());
}

#[wasm_bindgen]
pub fn api_acquire_string(a: &JsValue, b: &JsValue) {
    assert_eq!(a.as_string().unwrap(), "foo");
    assert_eq!(format!("{:?}", a), "JsValue(\"foo\")");
    assert_eq!(b.as_string(), None);
}

#[wasm_bindgen]
pub fn api_acquire_string2(a: &JsValue) -> String {
    a.as_string().unwrap_or("wrong".to_string())
}

#[wasm_bindgen_test]
fn eq_works() {
    js_eq_works();
}

#[wasm_bindgen]
pub fn eq_test(a: &JsValue, b: &JsValue) -> bool {
    a == b
}

#[wasm_bindgen]
#[allow(clippy::eq_op)]
pub fn eq_test1(a: &JsValue) -> bool {
    a == a
}

#[wasm_bindgen(variadic)]
pub fn api_completely_variadic(args: &JsValue) -> JsValue {
    args.into()
}

#[wasm_bindgen(variadic)]
pub fn api_variadic_with_prefixed_params(
    _first: &JsValue,
    _second: &JsValue,
    args: &JsValue,
) -> JsValue {
    args.into()
}

#[wasm_bindgen_test]
fn null_keeps_working() {
    assert_null(JsValue::null());
    assert_null(JsValue::null());
}

#[wasm_bindgen_test]
fn memory_accessor_appears_to_work() {
    let data = 3u32;
    let ptr = &data as *const u32 as u32;

    let my_mem = wasm_bindgen::memory();
    let mem = my_mem.dyn_into::<WebAssembly::Memory>().unwrap();
    let buf = mem.buffer();
    let slice = Uint8Array::new(&buf);
    let mut v = Vec::new();
    slice.subarray(ptr, ptr + 4).for_each(&mut {
        // Wrap v in AssertUnwindSafe: for_each's callback is not called inside a
        // panic-catching context, so the &mut Vec capture is safe across unwinds.
        let mut v = core::panic::AssertUnwindSafe(&mut v);
        move |val, _, _| v.push(val)
    });
    assert_eq!(v, [3, 0, 0, 0]);
}

#[wasm_bindgen_test]
fn instance_accessor_appears_to_work() {
    assert_instance(wasm_bindgen::instance(), wasm_bindgen::exports());
}

#[wasm_bindgen_test]
fn debug_output() {
    let test_iter = debug_values()
        .dyn_into::<js_sys::Array>()
        .unwrap()
        .values()
        .into_iter();
    let expecteds = vec![
        "JsValue(null)",
        "JsValue(undefined)",
        "JsValue(0)",
        "JsValue(1)",
        "JsValue(true)",
        "JsValue([1, 2, 3])",
        "JsValue(\"string\")",
        "JsValue(Object({\"test\":\"object\"}))",
        "JsValue([1, [2, 3]])",
        "JsValue(Function)",
        "JsValue(Set)",
        "JsValue(NaN)",
        "JsValue(Infinity)",
        "JsValue(-Infinity)",
        "JsValue(\"a\\\"b\\nc\")",
        "JsValue([1, undefined, 3])",
        "JsValue(Function)",
        "JsValue(Function(bar))",
    ];
    for (test, expected) in test_iter.zip(expecteds) {
        assert_eq!(format!("{:?}", test.unwrap()), expected);
    }
}

#[wasm_bindgen_test]
fn function_table_is() {
    assert_function_table(
        wasm_bindgen::function_table(),
        function_table_lookup as *const () as usize,
    );
}

#[no_mangle]
pub extern "C" fn function_table_lookup() {}

#[wasm_bindgen_test]
fn from_utf8_lossy_works() {
    let cases: &[&[u8]] = &[
        b"",
        b"hello",
        "héllo wörld ✓ 🎉".as_bytes(),
        "\u{feff}bom prefixed".as_bytes(),
        b"\xff",
        b"invalid \xff\xfe bytes",
        b"truncated \xe2\x82",
        b"overlong \xc0\xaf",
        b"surrogate \xed\xa0\x80",
    ];
    for bytes in cases {
        let expected = String::from_utf8_lossy(bytes);
        let value = JsValue::from_utf8_lossy(bytes);
        assert!(value.is_string());
        assert_eq!(value.as_string().unwrap(), expected);
        assert_eq!(value, JsValue::from_str(&expected));
    }
}

#[wasm_bindgen_test]
fn from_str_preserves_bom() {
    let s = "\u{feff}bar";
    assert_eq!(JsValue::from_str(s).as_string().unwrap(), s);
    assert_eq!(
        js_sys::JsString::from(s).length(),
        s.encode_utf16().count() as u32
    );
}

#[cfg(feature = "enable-interning")]
#[wasm_bindgen_test]
fn from_utf8_lossy_uses_intern_cache() {
    let s = "interned lossy";
    wasm_bindgen::intern(s);
    let a = JsValue::from_utf8_lossy(s.as_bytes());
    let b = JsValue::from_str(s);
    assert_eq!(a.as_string().unwrap(), s);
    assert_eq!(a, b);
    wasm_bindgen::unintern(s);
    assert_eq!(
        JsValue::from_utf8_lossy(s.as_bytes()).as_string().unwrap(),
        s
    );
}

#[cfg(feature = "enable-interning")]
#[wasm_bindgen_test]
fn interned_strings_of_every_length() {
    // Interned shortest first, so each length is looked up while it is still
    // longer than every key, and again once it is cached.
    let strings: Vec<String> = (0..40).map(|n| "é".repeat(n)).collect();
    let check = |s: &String| assert_eq!(JsValue::from_str(s).as_string().as_ref(), Some(s));
    for s in &strings {
        check(s);
        wasm_bindgen::intern(s);
        check(s);
    }
    let live = wasm_bindgen::externref_heap_live_count();
    for s in &strings {
        wasm_bindgen::intern(s);
    }
    assert_eq!(wasm_bindgen::externref_heap_live_count(), live);
    strings.iter().for_each(check);
    for s in &strings {
        wasm_bindgen::unintern(s);
    }
    assert_eq!(
        wasm_bindgen::externref_heap_live_count(),
        live - strings.len() as u32
    );
    strings.iter().for_each(check);
}

#[wasm_bindgen(module = "tests/wasm/api.js")]
extern "C" {
    fn clone_borrowed_roundtrip();
}

#[wasm_bindgen]
pub fn clone_borrowed(v: &JsValue) -> JsValue {
    let a = v.clone();
    let b = a.clone();
    drop(a);
    b
}

#[wasm_bindgen_test]
fn clone_borrowed_allocates() {
    let before = wasm_bindgen::externref_heap_live_count();
    clone_borrowed_roundtrip();
    assert_eq!(wasm_bindgen::externref_heap_live_count(), before);
}
