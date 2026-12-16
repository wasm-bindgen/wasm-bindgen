use wasm_bindgen::prelude::*;
use wasm_bindgen::SafeInteger;
use wasm_bindgen_test::*;

#[wasm_bindgen(module = "tests/wasm/validation.js")]
extern "C" {
    fn js_test_validation();
    fn js_call_closure(cb: &Closure<dyn Fn(u32) -> u32>, arg: JsValue) -> u32;
    #[wasm_bindgen(catch)]
    fn js_try_call_closure(cb: &Closure<dyn Fn(u32) -> u32>, arg: JsValue) -> Result<u32, JsValue>;
    fn js_call_inline_untrusted(cb: &dyn Fn(u32) -> u32, arg: JsValue) -> u32;
    #[wasm_bindgen(catch)]
    fn js_try_call_inline_untrusted(cb: &dyn Fn(u32) -> u32, arg: JsValue) -> Result<u32, JsValue>;
    #[wasm_bindgen(catch)]
    fn js_untrusted_bad_u32() -> Result<u32, JsValue>;
    #[wasm_bindgen(catch)]
    fn js_untrusted_bad_f64() -> Result<f64, JsValue>;
    #[wasm_bindgen(catch)]
    fn js_untrusted_bad_i64() -> Result<i64, JsValue>;
    #[wasm_bindgen(catch)]
    async fn js_untrusted_async_bad_u32() -> Result<u32, JsValue>;
    fn js_validation_mode() -> String;
}

#[wasm_bindgen(module = "tests/wasm/validation.js", trusted)]
extern "C" {
    fn js_call_inline_trusted(cb: &dyn Fn(u32) -> u32, arg: JsValue) -> u32;
    #[wasm_bindgen(catch)]
    fn js_trusted_bad_u32() -> Result<u32, JsValue>;
    #[wasm_bindgen(catch)]
    async fn js_trusted_async_bad_u32() -> Result<u32, JsValue>;
}

#[wasm_bindgen]
pub fn val_i8(x: i8) -> i8 {
    x
}
#[wasm_bindgen]
pub fn val_u8(x: u8) -> u8 {
    x
}
#[wasm_bindgen]
pub fn val_i16(x: i16) -> i16 {
    x
}
#[wasm_bindgen]
pub fn val_u16(x: u16) -> u16 {
    x
}
#[wasm_bindgen]
pub fn val_i32(x: i32) -> i32 {
    x
}
#[wasm_bindgen]
pub fn val_u32(x: u32) -> u32 {
    x
}
#[wasm_bindgen]
pub fn val_f32(x: f32) -> f32 {
    x
}
#[wasm_bindgen]
pub fn val_f64(x: f64) -> f64 {
    x
}
#[wasm_bindgen]
pub fn val_i64(x: i64) -> i64 {
    x
}
#[wasm_bindgen]
pub fn val_u64(x: u64) -> u64 {
    x
}
#[wasm_bindgen]
pub fn val_opt_i8(x: Option<i8>) -> Option<i8> {
    x
}
#[wasm_bindgen]
pub fn val_opt_u8(x: Option<u8>) -> Option<u8> {
    x
}
#[wasm_bindgen]
pub fn val_opt_i32(x: Option<i32>) -> Option<i32> {
    x
}
#[wasm_bindgen]
pub fn val_opt_u32(x: Option<u32>) -> Option<u32> {
    x
}
#[wasm_bindgen]
pub fn val_opt_f64(x: Option<f64>) -> Option<f64> {
    x
}
#[wasm_bindgen]
pub fn val_opt_i64(x: Option<i64>) -> Option<i64> {
    x
}
#[wasm_bindgen]
pub fn val_opt_u64(x: Option<u64>) -> Option<u64> {
    x
}
#[wasm_bindgen]
pub fn val_safe_i64(x: SafeInteger<i64>) -> SafeInteger<i64> {
    x
}
#[wasm_bindgen]
pub fn val_safe_u64(x: SafeInteger<u64>) -> SafeInteger<u64> {
    x
}
#[wasm_bindgen]
pub fn val_bool(x: bool) -> bool {
    x
}
#[wasm_bindgen]
pub fn val_string(x: String) -> String {
    x
}
#[wasm_bindgen(trusted)]
pub fn val_trusted_u32(x: u32) -> u32 {
    x
}
#[wasm_bindgen(trusted)]
pub fn val_trusted_i64(x: i64) -> i64 {
    x
}

#[wasm_bindgen_test]
fn test_exports() {
    js_test_validation();
}

fn is_type_error<T>(res: Result<T, JsValue>) -> bool {
    res.is_err_and(|e| e.is_instance_of::<js_sys::TypeError>())
}

#[wasm_bindgen_test]
fn test_closures_and_imports_trust() {
    let mode = js_validation_mode();
    let untrusted_validated = mode != "none";
    let trusted_validated = mode == "all";

    // A number converts as Wasm's `ToInt32` does, validated or not.
    let untrusted = Closure::new(|x: u32| x);
    assert_eq!(js_call_closure(&untrusted, JsValue::from_f64(1.9)), 1);
    assert_eq!(
        js_call_closure(&untrusted, JsValue::from_f64(-5.0)),
        u32::MAX - 4
    );
    assert_eq!(
        js_call_closure(&untrusted, JsValue::from_f64(f64::INFINITY)),
        0
    );

    // A default closure is untrusted.
    if untrusted_validated {
        assert!(is_type_error(js_try_call_closure(
            &untrusted,
            JsValue::from_str("42")
        )));
        assert!(is_type_error(js_try_call_closure(
            &untrusted,
            JsValue::UNDEFINED
        )));
    } else {
        assert_eq!(
            js_try_call_closure(&untrusted, JsValue::from_str("42")),
            Ok(42)
        );
        assert_eq!(js_try_call_closure(&untrusted, JsValue::UNDEFINED), Ok(0));
    }

    // A trusted closure is only validated under `all`.
    let trusted = unsafe { Closure::new_trusted(|x: u32| x) };
    if trusted_validated {
        assert!(is_type_error(js_try_call_closure(
            &trusted,
            JsValue::from_str("42")
        )));
    } else {
        assert_eq!(js_call_closure(&trusted, JsValue::from_str("42")), 42);
        assert_eq!(js_call_closure(&trusted, JsValue::UNDEFINED), 0);
    }

    // An inline callback inherits trust from its extern block.
    let cb = |x: u32| x;
    assert_eq!(
        js_call_inline_untrusted(&cb, JsValue::from_f64(-1.0)),
        u32::MAX
    );
    let inline = js_try_call_inline_untrusted(&cb, JsValue::from_str("7"));
    if untrusted_validated {
        assert!(is_type_error(inline));
    } else {
        assert_eq!(inline, Ok(7));
    }
    if !trusted_validated {
        assert_eq!(js_call_inline_trusted(&cb, JsValue::from_str("7")), 7);
    }

    // An untrusted import's return value is validated.
    if untrusted_validated {
        assert!(is_type_error(js_untrusted_bad_u32()));
        assert!(is_type_error(js_untrusted_bad_f64()));
        assert!(is_type_error(js_untrusted_bad_i64()));
    } else {
        assert_eq!(js_untrusted_bad_u32(), Ok(42));
        assert_eq!(js_untrusted_bad_f64(), Ok(3.5));
        assert_eq!(js_untrusted_bad_i64(), Ok(99));
    }

    // A trusted import's return value is only validated under `all`.
    let trusted_ret = js_trusted_bad_u32();
    if trusted_validated {
        assert!(is_type_error(trusted_ret));
    } else {
        assert_eq!(trusted_ret, Ok(42));
    }
}

#[wasm_bindgen_test]
async fn test_async_import_validation() {
    let mode = js_validation_mode();

    // An untrusted async import rejects with `TypeError` instead of hanging.
    let res = js_untrusted_async_bad_u32().await;
    if mode != "none" {
        assert!(is_type_error(res));
    } else {
        assert_eq!(res, Ok(42));
    }

    // A trusted async import is only validated under `all`.
    let res = js_trusted_async_bad_u32().await;
    if mode == "all" {
        assert!(is_type_error(res));
    } else {
        assert_eq!(res, Ok(42));
    }
}
