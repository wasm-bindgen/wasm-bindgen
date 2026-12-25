use wasm_bindgen::convert::RefIntoWasmAbi;
use wasm_bindgen::prelude::*;
use wasm_bindgen::SafeInteger;
use wasm_bindgen_test::*;

#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoubleRefNumEnum {
    One = 1,
    Two = 2,
}

#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoubleRefStrEnum {
    Alpha = "alpha",
    Beta = "beta",
}

#[wasm_bindgen(module = "tests/wasm/double_ref.js")]
extern "C" {
    fn check_double_ref_u32(
        val: &&u32,
        opt_some: Option<&&u32>,
        opt_none: Option<&&u32>,
        null_some: Nullable<&&u32>,
        null_val: Nullable<&&u32>,
    );
    fn check_double_ref_safe_int(
        val: &&SafeInteger<u64>,
        opt_some: Option<&&SafeInteger<u64>>,
        opt_none: Option<&&SafeInteger<u64>>,
        null_some: Nullable<&&SafeInteger<u64>>,
        null_val: Nullable<&&SafeInteger<u64>>,
    );
    fn check_double_ref_str(
        s: &&str,
        opt_s: Option<&&str>,
        null_s: Nullable<&&str>,
        owned: &&String,
        opt_owned: Option<&&String>,
    );
    fn check_double_ref_jsvalue(
        v: &&JsValue,
        opt_v: Option<&&JsValue>,
        null_v: Nullable<&&JsValue>,
    );
    fn check_ref_jserror(e1: &JsError, e2: &&JsError);
    fn check_ref_num_enum(
        a: &DoubleRefNumEnum,
        b: &&DoubleRefNumEnum,
        opt_a: Option<&DoubleRefNumEnum>,
        opt_none: Option<&DoubleRefNumEnum>,
        null_a: Nullable<&DoubleRefNumEnum>,
        null_val: Nullable<&DoubleRefNumEnum>,
        opt_b: Option<&&DoubleRefNumEnum>,
        null_b: Nullable<&&DoubleRefNumEnum>,
    );
    fn check_ref_str_enum(
        a: &DoubleRefStrEnum,
        b: &&DoubleRefStrEnum,
        opt_a: Option<&DoubleRefStrEnum>,
        opt_none: Option<&DoubleRefStrEnum>,
        null_a: Nullable<&DoubleRefStrEnum>,
        null_val: Nullable<&DoubleRefStrEnum>,
        opt_b: Option<&&DoubleRefStrEnum>,
        null_b: Nullable<&&DoubleRefStrEnum>,
    );
    fn check_double_ref_slice(
        memory: JsValue,
        bytes: &&[u8],
        opt_bytes: Option<&&[u8]>,
        opt_none: Option<&&[u8]>,
        null_bytes: Nullable<&&[u8]>,
        null_val: Nullable<&&[u8]>,
        #[wasm_bindgen(vec = array)] as_array: &&[u8],
    );
    #[wasm_bindgen(experimental_generic_mono)]
    fn check_generic_ref_vec_array<T: RefIntoWasmAbi>(#[wasm_bindgen(vec = array)] x: &T);
}

#[wasm_bindgen_test]
fn double_ref_primitives_and_safe_int() {
    let n = 42u32;
    let r = &n;
    check_double_ref_u32(&r, Some(&r), None, Nullable::Value(&r), Nullable::Null);

    let safe = SafeInteger::new(9007199254740991u64).unwrap();
    let rs = &safe;
    check_double_ref_safe_int(&rs, Some(&rs), None, Nullable::Value(&rs), Nullable::Null);
}

#[wasm_bindgen_test]
fn double_ref_strings_and_js() {
    let s: &str = "hello";
    let owned = String::from("world");
    let owned_ref = &owned;
    check_double_ref_str(&s, Some(&s), Nullable::Null, &owned_ref, Some(&owned_ref));

    let val = JsValue::from_str("jsv");
    let val_ref = &val;
    check_double_ref_jsvalue(&val_ref, Some(&val_ref), Nullable::Null);

    let err = JsError::new("boom");
    let err_ref = &err;
    check_ref_jserror(err_ref, &err_ref);
}

#[wasm_bindgen_test]
fn ref_and_double_ref_enums() {
    let n1 = DoubleRefNumEnum::One;
    let n2 = DoubleRefNumEnum::Two;
    let rn2 = &n2;
    check_ref_num_enum(
        &n1,
        &rn2,
        Some(&n1),
        None,
        Nullable::Value(&n2),
        Nullable::Null,
        Some(&rn2),
        Nullable::Null,
    );

    let s1 = DoubleRefStrEnum::Alpha;
    let s2 = DoubleRefStrEnum::Beta;
    let rs2 = &s2;
    check_ref_str_enum(
        &s1,
        &rs2,
        Some(&s1),
        None,
        Nullable::Value(&s2),
        Nullable::Null,
        Some(&rs2),
        Nullable::Null,
    );
}

#[wasm_bindgen_test]
fn double_ref_slice_copies_and_respects_vec_mode() {
    let data = [1u8, 2, 3];
    let slice: &[u8] = &data;
    check_double_ref_slice(
        wasm_bindgen::memory(),
        &slice,
        Some(&slice),
        None,
        Nullable::Value(&slice),
        Nullable::Null,
        &slice,
    );
    check_generic_ref_vec_array(&slice);
}
