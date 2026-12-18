//! `Option<T>` and `Nullable<T>` as sequence elements (borrowed slices and
//! owned vectors) and borrowed values, both as plain imports and under
//! `experimental_generic_mono`.

use js_sys::JsString;
use wasm_bindgen::convert::RefIntoWasmAbi;
use wasm_bindgen::prelude::*;
use wasm_bindgen_test::*;

#[wasm_bindgen]
pub enum ElementLevel {
    Low = 1,
    High = 2,
}

#[wasm_bindgen]
pub enum ElementName {
    A = "a",
    B = "b",
}

#[wasm_bindgen(module = "tests/wasm/nullable_elements.js")]
extern "C" {
    #[wasm_bindgen(js_name = describe)]
    fn opt_levels(v: &[Option<ElementLevel>]) -> String;
    #[wasm_bindgen(js_name = describe)]
    fn nullable_levels(v: &[Nullable<ElementLevel>]) -> String;
    #[wasm_bindgen(js_name = describe)]
    fn opt_names(v: &[Option<ElementName>]) -> String;
    #[wasm_bindgen(js_name = describe)]
    fn nullable_opt_names(v: &[Nullable<Option<ElementName>>]) -> String;
    #[wasm_bindgen(js_name = echo)]
    fn echo_ref_level(v: &ElementLevel) -> JsValue;
    #[wasm_bindgen(js_name = echo)]
    fn echo_ref_opt_name(v: &Option<ElementName>) -> JsValue;
    #[wasm_bindgen(js_name = echo)]
    fn echo_ref_nullable_level(v: &Nullable<ElementLevel>) -> JsValue;
    #[wasm_bindgen(js_name = describe)]
    fn opt_f64s(v: &[Option<f64>]) -> String;
    #[wasm_bindgen(js_name = describe)]
    fn nullable_f64s(v: &[Nullable<f64>]) -> String;
    #[wasm_bindgen(js_name = describe)]
    fn nullable_opt_u8s(v: &[Nullable<Option<u8>>]) -> String;
    #[wasm_bindgen(js_name = describe)]
    fn opt_js_strings(v: &[Option<JsString>]) -> String;
    #[wasm_bindgen(js_name = describe)]
    fn nullable_js_strings(v: &[Nullable<JsString>]) -> String;
    #[wasm_bindgen(js_name = describe)]
    fn opt_strings(v: &[Option<String>]) -> String;
    #[wasm_bindgen(js_name = describe)]
    fn nullable_strings(v: &[Nullable<String>]) -> String;
    #[wasm_bindgen(js_name = describe)]
    fn nullable_strs(v: &[Nullable<&str>]) -> String;
    #[wasm_bindgen(js_name = describe)]
    fn opt_nullable_strings_slice(v: Option<&[Nullable<String>]>) -> String;
    #[wasm_bindgen(experimental_generic_mono, js_name = describe)]
    fn mono_slice<T: RefIntoWasmAbi>(v: &[T]) -> String;

    #[wasm_bindgen(js_name = echo)]
    fn echo_ref_nullable_opt_string(v: &Nullable<Option<String>>) -> JsValue;
    #[wasm_bindgen(js_name = echo)]
    fn echo_ref_f64(v: &f64) -> f64;
    #[wasm_bindgen(js_name = echo)]
    fn echo_ref_opt_f64(v: &Option<f64>) -> JsValue;
    #[wasm_bindgen(experimental_generic_mono, js_name = echo)]
    fn mono_ref<T: RefIntoWasmAbi>(v: &T) -> JsValue;
}

#[wasm_bindgen_test]
fn slices() {
    assert_eq!(
        opt_f64s(&[Some(1.5), None, Some(-2.0)]),
        "Array:[1.5,\"undefined\",-2]"
    );
    assert_eq!(
        nullable_f64s(&[Nullable::Value(1.5), Nullable::Null]),
        "Array:[1.5,null]"
    );
    assert_eq!(
        nullable_opt_u8s(&[
            Nullable::Value(Some(7)),
            Nullable::Null,
            Nullable::Value(None)
        ]),
        "Array:[7,null,\"undefined\"]"
    );
    assert_eq!(
        opt_js_strings(&[Some(JsString::from("a")), None]),
        "Array:[\"a\",\"undefined\"]"
    );
    assert_eq!(
        nullable_js_strings(&[Nullable::Value(JsString::from("a")), Nullable::Null]),
        "Array:[\"a\",null]"
    );
    assert_eq!(
        opt_strings(&[Some("a".to_string()), None]),
        "Array:[\"a\",\"undefined\"]"
    );
    assert_eq!(
        nullable_strings(&[Nullable::Value("a".to_string()), Nullable::Null]),
        "Array:[\"a\",null]"
    );
    assert_eq!(
        nullable_strs(&[Nullable::Value("a"), Nullable::Null]),
        "Array:[\"a\",null]"
    );
    assert_eq!(
        opt_levels(&[Some(ElementLevel::High), None, Some(ElementLevel::Low)]),
        "Array:[2,\"undefined\",1]"
    );
    assert_eq!(
        nullable_levels(&[Nullable::Value(ElementLevel::Low), Nullable::Null]),
        "Array:[1,null]"
    );
    assert_eq!(
        opt_names(&[Some(ElementName::B), None]),
        "Array:[\"b\",\"undefined\"]"
    );
    assert_eq!(
        nullable_opt_names(&[
            Nullable::Value(Some(ElementName::A)),
            Nullable::Null,
            Nullable::Value(None)
        ]),
        "Array:[\"a\",null,\"undefined\"]"
    );
    assert_eq!(nullable_strings(&[]), "Array:[]");
    assert_eq!(opt_nullable_strings_slice(None), "undefined");
    assert_eq!(
        opt_nullable_strings_slice(Some(&[Nullable::Null])),
        "Array:[null]"
    );
}

#[wasm_bindgen_test]
fn mono_slices() {
    assert_eq!(mono_slice(&[Some(1.5), None]), "Array:[1.5,\"undefined\"]");
    assert_eq!(
        mono_slice(&[Nullable::Value(JsString::from("a")), Nullable::Null]),
        "Array:[\"a\",null]"
    );
    assert_eq!(
        mono_slice(&[Nullable::Value("a".to_string()), Nullable::Null]),
        "Array:[\"a\",null]"
    );
}

// A borrowed scalar crosses by copy, so `&T` and `Option<&T>` have `T`'s
// ABIs, and `&Nullable<Option<T>>` is `Nullable<Option<&T>>`'s.
#[wasm_bindgen_test]
fn borrowed() {
    assert!(echo_ref_nullable_opt_string(&Nullable::Value(None)).is_undefined());
    assert!(echo_ref_nullable_opt_string(&Nullable::Null).is_null());
    assert_eq!(
        echo_ref_nullable_opt_string(&Nullable::Value(Some("a".to_string()))),
        "a"
    );
    assert_eq!(echo_ref_f64(&1.5), 1.5);
    assert_eq!(echo_ref_opt_f64(&Some(1.5)), 1.5);
    assert!(echo_ref_opt_f64(&None).is_undefined());
    assert_eq!(echo_ref_level(&ElementLevel::High), 2);
    assert_eq!(echo_ref_opt_name(&Some(ElementName::B)), "b");
    assert!(echo_ref_opt_name(&None).is_undefined());
    assert!(echo_ref_nullable_level(&Nullable::Null).is_null());
    assert_eq!(
        echo_ref_nullable_level(&Nullable::Value(ElementLevel::Low)),
        1
    );
    assert_eq!(mono_ref(&ElementLevel::Low), 1);
    assert_eq!(mono_ref(&1.5), 1.5);
    assert!(mono_ref(&Nullable::<f64>::Null).is_null());
    assert_eq!(mono_ref(&"a"), "a");
}

// An owned vector crosses by its element's own ABI, as a slice does.
mod owned {
    use super::*;

    #[wasm_bindgen(module = "tests/wasm/nullable_elements.js")]
    extern "C" {
        // No JS class backs it, so its values are whatever JS passes.
        type Opaque;

        #[wasm_bindgen(js_name = describe)]
        fn opt_f64s(v: Vec<Option<f64>>) -> String;
        #[wasm_bindgen(js_name = describe)]
        fn nullable_strings(v: Vec<Nullable<String>>) -> String;
        #[wasm_bindgen(js_name = describe)]
        fn nullable_opt_u8s(v: Vec<Nullable<Option<u8>>>) -> String;
        #[wasm_bindgen(js_name = echo)]
        fn echo_opt_f64s(v: Vec<Option<f64>>) -> Vec<Option<f64>>;
        #[wasm_bindgen(js_name = echo)]
        fn echo_nullable_strings(v: Vec<Nullable<String>>) -> Vec<Nullable<String>>;
        #[wasm_bindgen(js_name = echo)]
        fn echo_opt_opaques(v: Vec<Option<Opaque>>) -> Vec<Option<Opaque>>;
        #[wasm_bindgen(js_name = echo)]
        fn echo_nullable_opaques(v: Vec<Nullable<Opaque>>) -> Vec<Nullable<Opaque>>;
        #[wasm_bindgen(js_name = echo)]
        fn echo_nullable_opt_opaques(
            v: Vec<Nullable<Option<Opaque>>>,
        ) -> Vec<Nullable<Option<Opaque>>>;
        #[wasm_bindgen(js_name = describe)]
        fn describe_nullable_opt_opaques(v: Vec<Nullable<Option<Opaque>>>) -> String;
        #[wasm_bindgen(js_name = echo)]
        fn echo_opt_byte_vecs(v: Vec<Option<Vec<u8>>>) -> Vec<Option<Vec<u8>>>;
    }

    fn opaque(v: &str) -> Opaque {
        JsValue::from(v).unchecked_into()
    }

    fn text(v: &Opaque) -> String {
        v.unchecked_ref::<JsValue>().as_string().unwrap()
    }

    #[wasm_bindgen_test]
    fn vectors() {
        assert_eq!(
            opt_f64s(vec![Some(1.5), None, Some(-2.0)]),
            "Array:[1.5,\"undefined\",-2]"
        );
        assert_eq!(
            nullable_strings(vec![Nullable::Value("a".to_string()), Nullable::Null]),
            "Array:[\"a\",null]"
        );
        assert_eq!(
            nullable_opt_u8s(vec![
                Nullable::Value(Some(7)),
                Nullable::Null,
                Nullable::Value(None)
            ]),
            "Array:[7,null,\"undefined\"]"
        );
        assert_eq!(echo_opt_f64s(vec![Some(1.5), None]), vec![Some(1.5), None]);
        assert_eq!(
            echo_nullable_strings(vec![Nullable::Null, Nullable::Value("a".to_string())]),
            vec![Nullable::Null, Nullable::Value("a".to_string())]
        );
        assert_eq!(
            echo_opt_byte_vecs(vec![Some(vec![1, 2]), None, Some(vec![])]),
            vec![Some(vec![1, 2]), None, Some(vec![])]
        );
    }

    #[wasm_bindgen_test]
    fn opaque_vectors() {
        let v = echo_opt_opaques(vec![Some(opaque("a")), None]);
        assert_eq!(v.len(), 2);
        assert_eq!(text(v[0].as_ref().unwrap()), "a");
        assert!(v[1].is_none());

        let v = echo_nullable_opaques(vec![Nullable::Null, Nullable::Value(opaque("b"))]);
        assert!(matches!(v[0], Nullable::Null));
        assert!(matches!(&v[1], Nullable::Value(o) if text(o) == "b"));

        let v = echo_nullable_opt_opaques(vec![
            Nullable::Value(Some(opaque("c"))),
            Nullable::Null,
            Nullable::Value(None),
        ]);
        assert!(matches!(&v[0], Nullable::Value(Some(o)) if text(o) == "c"));
        assert!(matches!(v[1], Nullable::Null));
        assert!(matches!(v[2], Nullable::Value(None)));
        assert_eq!(
            describe_nullable_opt_opaques(vec![Nullable::Null, Nullable::Value(None)]),
            "Array:[null,\"undefined\"]"
        );
    }
}
