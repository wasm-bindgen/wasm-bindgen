//! A tuple crosses as a JS array of its parts: a bare one through the cell
//! it spills to, one held by a sequence or another tuple as an inline cell,
//! each in both directions.

use wasm_bindgen::convert::{FromWasmAbi, IntoWasmAbi, RefIntoWasmAbi};
use wasm_bindgen::prelude::*;
use wasm_bindgen_test::*;

type Wide = (u8, i16, u32, f32, f64, bool, char, String);
type Deep = ((u32, u32), (String, (f64, u8)));
/// An inner tuple keeps its trailing padding, as a `#[repr(C)]` record does.
type Padding = ((f64, u8), u8, (u8, u16), Vec<((u16, f64), u8)>);
type Tree = (u32, Vec<(String, (f64, u8))>);

#[wasm_bindgen(module = "tests/wasm/tuples.js")]
extern "C" {
    fn js_exports();
    fn js_rejects_wrong_arrays();
    fn js_reads_parts_once();
    fn js_optional_exports();
    async fn js_async_exports();

    fn js_swap(p: (u32, String)) -> (String, u32);
    fn js_nested(p: (u32, (f64, u32))) -> (u32, (f64, u32));
    fn js_scale(v: Vec<(String, f64)>) -> Vec<(String, f64)>;
    fn js_single(p: (String,)) -> (String,);
    fn js_triple(p: (String, f64, bool)) -> (bool, f64, String);
    fn js_wide(p: Wide) -> Wide;
    fn js_deep(p: Deep) -> Deep;
    fn js_padding(p: Padding) -> Padding;
    fn js_tree(p: Tree) -> Tree;
    fn js_handles(p: (JsValue, Option<f64>)) -> (JsValue, Option<f64>);
    fn js_optional(p: Option<(u32, String)>) -> Option<(String, u32)>;
    fn js_optionals(v: Vec<Option<(u32, String)>>) -> Vec<Option<(u32, String)>>;
    fn js_optional_part(p: (u32, Option<(String, f64)>)) -> (u32, Option<(String, f64)>);
    fn js_lent_parts(p: (&str, u32, &JsValue)) -> String;
    #[wasm_bindgen(catch)]
    fn js_fallible(ok: bool) -> Result<(u32, String), JsValue>;
    fn js_callback(f: &dyn Fn((u32, String)) -> (String, u32)) -> (String, u32);
    fn js_closure(f: &Closure<dyn FnMut((u32, (u32, u32))) -> u32>) -> u32;
    fn js_identity(v: JsValue) -> JsValue;

    fn js_part_kinds();
    fn js_wide_numbers(p: (i64, u128, bool, char)) -> (i64, u128, bool, char);
    fn js_bytes(p: (Vec<u8>, Box<[f64]>)) -> (Vec<u8>, Box<[f64]>);
    fn js_structs(p: (TuplePoint, Vec<(TuplePoint, u32)>)) -> (TuplePoint, Vec<(TuplePoint, u32)>);
    fn js_enums(
        p: (TupleEnum, Option<TupleEnum>, TupleColor),
    ) -> (TupleEnum, Option<TupleEnum>, TupleColor);
    fn js_lent_slices(p: (&[u8], &[String], u32)) -> u32;
    fn js_lent_elements(v: Vec<(&str, u32)>) -> String;
    fn js_lent_closure(p: (&dyn Fn(u32) -> u32, u32)) -> u32;

    fn js_borrowed(p: &(String, u32, JsValue)) -> String;
    fn js_borrowed_nested(p: &((u32, String), Option<(String, f64)>, &str)) -> String;
    fn js_borrowed_slice(v: &[(String, u32)]) -> String;
    fn js_borrowed_optional(p: Option<&(String, u32)>) -> String;

    #[wasm_bindgen(experimental_generic_mono, js_name = js_identity)]
    fn js_mono<T: IntoWasmAbi + FromWasmAbi>(x: T) -> T;
    #[wasm_bindgen(experimental_generic_mono, js_name = js_identity)]
    fn js_mono_vec<T: IntoWasmAbi + FromWasmAbi>(x: Vec<T>) -> Vec<T>;
    #[wasm_bindgen(experimental_generic_mono, js_name = js_identity)]
    fn js_mono_part<T: IntoWasmAbi + FromWasmAbi>(x: (T, Vec<(T, u32)>)) -> (T, Vec<(T, u32)>);
    #[wasm_bindgen(experimental_generic_mono, js_name = js_show)]
    fn js_mono_ref<T: RefIntoWasmAbi>(x: &T) -> String;
    #[wasm_bindgen(experimental_generic_mono, js_name = js_show)]
    fn js_mono_slice<T: RefIntoWasmAbi>(x: &[T]) -> String;
    #[wasm_bindgen(experimental_generic_mono, js_name = js_apply)]
    fn js_mono_callback<T, U>(x: T, f: &dyn Fn(T) -> U) -> U
    where
        T: IntoWasmAbi + FromWasmAbi,
        U: IntoWasmAbi + FromWasmAbi;

    pub type TupleThing;
    fn js_thing() -> TupleThing;
    fn js_more_kinds(p: MoreKinds) -> MoreKinds;
    fn js_more_parts();
    fn js_owned_closure(p: (Closure<dyn FnMut(u32) -> u32>, u32)) -> u32;

    fn js_rejections_leak_nothing(memory: JsValue);
    fn js_memory_bytes(memory: &JsValue) -> f64;
    #[wasm_bindgen(catch)]
    fn js_leak_throws(p: (String, Vec<(String, u32)>)) -> Result<(), JsValue>;
    #[wasm_bindgen(catch)]
    fn js_leak_returns(case: u32) -> Result<(String, Option<(String, TupleEnum)>), JsValue>;
    fn js_leak_closure(f: &Closure<dyn FnMut((String, TupleEnum))>, memory: JsValue);
}

#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TupleEnum {
    A = 0,
    B = 1,
}

#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TupleColor {
    Red = "red",
    Blue = "blue",
}

#[wasm_bindgen]
#[derive(Clone, Debug, PartialEq)]
pub struct TuplePoint {
    pub x: u32,
}

#[wasm_bindgen]
impl TuplePoint {
    #[wasm_bindgen(constructor)]
    pub fn new(x: u32) -> TuplePoint {
        TuplePoint { x }
    }
}

#[wasm_bindgen]
pub fn tuple_point_string(p: (TuplePoint, String, (TuplePoint, String))) -> String {
    format!("{}{}{}{}", p.0.x, p.1, p.2 .0.x, p.2 .1)
}

#[wasm_bindgen]
pub fn tuple_point_strings(v: Vec<(TuplePoint, String)>) -> u32 {
    v.iter().map(|(p, s)| p.x + s.len() as u32).sum()
}

#[wasm_bindgen]
pub fn tuple_wide_numbers(p: (i64, u128, bool, char)) -> (i64, u128, bool, char) {
    (-p.0, p.1 + 1, !p.2, p.3)
}

#[wasm_bindgen]
pub fn tuple_bytes(p: (Vec<u8>, Box<[f64]>)) -> (Vec<u8>, Box<[f64]>) {
    (p.0.into_iter().rev().collect(), p.1)
}

#[wasm_bindgen]
pub fn tuple_structs(
    p: (TuplePoint, Vec<(TuplePoint, u32)>),
) -> (TuplePoint, Vec<(TuplePoint, u32)>) {
    (TuplePoint { x: p.0.x + 1 }, p.1.into_iter().rev().collect())
}

#[wasm_bindgen]
pub fn tuple_enums(
    p: (TupleEnum, Option<TupleEnum>, TupleColor),
) -> (TupleEnum, Option<TupleEnum>, TupleColor) {
    p
}

#[wasm_bindgen]
pub fn tuple_static_parts() -> (&'static str, u32) {
    ("static", 1)
}

#[wasm_bindgen]
#[derive(Clone, Debug, PartialEq)]
pub enum TupleUnion {
    Red = "red",
    Count(u32),
    Pair((u32, String)),
}

type MoreKinds = (
    TupleThing,
    Vec<Vec<(u32, String)>>,
    Nullable<String>,
    Option<Vec<(u8, u8)>>,
    (TupleUnion, Vec<TupleUnion>),
);

#[wasm_bindgen]
pub fn tuple_more_kinds(p: MoreKinds) -> MoreKinds {
    p
}

#[wasm_bindgen]
pub fn tuple_leak_enum(_p: (String, TupleEnum)) {}

#[wasm_bindgen]
pub fn tuple_leak_number(_p: (String, u32)) {}

#[wasm_bindgen]
pub fn tuple_leak_nested(_p: (String, (u32, (String, TupleEnum)))) {}

#[wasm_bindgen]
pub fn tuple_leak_optional(_p: (Option<(String, f64)>, Option<(String, TupleEnum)>)) {}

#[wasm_bindgen]
pub fn tuple_leak_vec(_v: Vec<(String, TupleEnum)>) {}

#[wasm_bindgen]
pub fn tuple_leak_returns(case: u32) -> bool {
    js_leak_returns(case).is_ok()
}

#[wasm_bindgen]
pub fn tuple_leak_second(_p: (String, u32), _q: (String, TupleEnum)) {}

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

#[wasm_bindgen]
pub fn tuple_single(p: (String,)) -> (String,) {
    (p.0 + "!",)
}

#[wasm_bindgen]
pub fn tuple_triple(p: (String, f64, bool)) -> (bool, f64, String) {
    (!p.2, p.1 * 2.0, p.0 + "!")
}

#[wasm_bindgen]
pub fn tuple_wide(p: Wide) -> Wide {
    (
        p.0 + 1,
        p.1 - 1,
        p.2 + 1,
        p.3 * 2.0,
        p.4 * 2.0,
        !p.5,
        p.6.to_ascii_uppercase(),
        p.7 + "!",
    )
}

#[wasm_bindgen]
pub fn tuple_deep(p: Deep) -> Deep {
    let ((a, b), (s, (f, n))) = p;
    ((b, a), (s + "!", (f + 0.5, n + 1)))
}

#[wasm_bindgen]
pub fn tuple_padding(p: Padding) -> Padding {
    p
}

#[wasm_bindgen]
pub fn tuple_tree(p: Tree) -> Tree {
    (p.0 + 1, p.1.into_iter().rev().collect())
}

#[wasm_bindgen]
pub fn tuple_handles(p: (JsValue, Option<f64>)) -> (JsValue, Option<f64>) {
    p
}

#[wasm_bindgen]
pub fn tuple_optional(p: Option<(u32, String)>) -> Option<(String, u32)> {
    p.map(|(n, s)| (s, n))
}

#[wasm_bindgen]
pub fn tuple_optionals(v: Vec<Option<(u32, String)>>) -> Vec<Option<(u32, String)>> {
    v.into_iter().rev().collect()
}

#[wasm_bindgen]
pub fn tuple_optional_part(p: (u32, Option<(String, f64)>)) -> (u32, Option<(String, f64)>) {
    (p.0 + 1, p.1.map(|(s, f)| (s + "!", f * 2.0)))
}

#[wasm_bindgen]
pub async fn tuple_async(p: (u32, String)) -> (String, u32) {
    (p.1, p.0)
}

#[wasm_bindgen]
pub struct TupleHolder {
    pub point: (f64, f64),
}

#[wasm_bindgen]
impl TupleHolder {
    #[wasm_bindgen(constructor)]
    pub fn new(point: (f64, f64)) -> TupleHolder {
        TupleHolder { point }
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
fn reads_parts_once() {
    js_reads_parts_once();
}

#[wasm_bindgen_test]
fn optional_exports() {
    js_optional_exports();
}

#[wasm_bindgen_test]
async fn async_exports() {
    js_async_exports().await;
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

#[wasm_bindgen_test]
fn arities() {
    assert_eq!(js_single(("a".into(),)), ("a!".to_string(),));
    assert_eq!(
        js_triple(("a".into(), 1.5, true)),
        (false, 3.0, "a!".to_string())
    );
    assert_eq!(
        js_wide((1, -2, 3, 0.5, 1.5, true, 'a', "s".into())),
        (2, -3, 4, 1.0, 3.0, false, 'A', "s!".to_string())
    );
}

#[wasm_bindgen_test]
fn nesting() {
    assert_eq!(
        js_deep(((1, 2), ("a".into(), (0.5, 3)))),
        ((2, 1), ("a!".to_string(), (1.0, 4)))
    );
    assert_eq!(
        js_tree((1, vec![("a".into(), (0.5, 1)), ("b".into(), (1.5, 2))])),
        (
            2,
            vec![("b".to_string(), (1.5, 2)), ("a".to_string(), (0.5, 1))]
        )
    );
    assert_eq!(js_tree((0, Vec::new())), (1, Vec::new()));
    let padding: Padding = ((1.5, 2), 3, (4, 5), vec![((6, 7.5), 8), ((9, 10.5), 11)]);
    assert_eq!(js_padding(padding.clone()), padding);
    assert_eq!(
        js_handles((JsValue::from("x"), Some(1.5))),
        (JsValue::from("x"), Some(1.5))
    );
    assert_eq!(js_handles((JsValue::NULL, None)), (JsValue::NULL, None));
}

#[wasm_bindgen_test]
fn optionals() {
    assert_eq!(
        js_optional(Some((7, "x".into()))),
        Some(("x".to_string(), 7))
    );
    assert_eq!(js_optional(None), None);
    assert_eq!(
        js_optionals(vec![Some((1, "a".into())), None]),
        vec![None, Some((1, "a".to_string()))]
    );
    assert_eq!(
        js_optional_part((1, Some(("a".into(), 1.5)))),
        (2, Some(("a!".to_string(), 3.0)))
    );
    assert_eq!(js_optional_part((1, None)), (2, None));
}

#[wasm_bindgen_test]
fn lent_parts() {
    let s = String::from("ü");
    assert_eq!(js_lent_parts((&s, 2, &JsValue::from("v"))), "ü2v");
    assert_eq!(s, "ü");
}

#[wasm_bindgen_test]
fn fallible_imports() {
    assert_eq!(js_fallible(true).unwrap(), (1, "ok".to_string()));
    assert!(js_fallible(false).is_err());
}

#[wasm_bindgen_test]
fn callbacks() {
    assert_eq!(js_callback(&|(n, s)| (s, n + 1)), ("cb".to_string(), 8));

    let closure = Closure::new(|(a, (b, c)): (u32, (u32, u32))| a + b + c);
    assert_eq!(js_closure(&closure), 6);
}

#[wasm_bindgen_test]
fn js_values() {
    use wasm_bindgen::convert::TryFromJsValue;

    let value = JsValue::from((1u32, ("a".to_string(), 2.5f64)));
    let back = <(u32, (String, f64))>::try_from_js_value(js_identity(value)).unwrap();
    assert_eq!(back, (1, ("a".to_string(), 2.5)));

    let wrong = JsValue::from((1u32, 2u32, 3u32));
    assert!(<(u32, u32)>::try_from_js_value(wrong.clone()).is_err());
    assert!(<(u32, String, u32)>::try_from_js_value(wrong).is_err());
    assert!(<(u32, u32)>::try_from_js_value(JsValue::from("ab")).is_err());
}

/// Leaked, 100 calls each owning 200 KB would grow memory by 20 MB.
fn assert_flat(mut f: impl FnMut()) {
    let bytes = || js_memory_bytes(&wasm_bindgen::memory());
    f();
    let before = bytes();
    for _ in 0..100 {
        f();
    }
    assert!(bytes() - before < 4.0 * 1024.0 * 1024.0);
}

#[wasm_bindgen_test]
fn rejections_leak_nothing() {
    js_rejections_leak_nothing(wasm_bindgen::memory());

    let big = "a".repeat(200 * 1024);
    // What JS was given is released when the import throws.
    assert_flat(|| {
        let given = (big.clone(), vec![(big.clone(), 1)]);
        assert!(js_leak_throws(given).is_err());
    });
    // Every part of a return that JS's glue rejects is released.
    for case in 1..4 {
        assert_flat(|| assert!(js_leak_returns(case).is_err()));
    }
    assert_eq!(
        js_leak_returns(4).unwrap(),
        ("a".to_string(), Some(("b".to_string(), TupleEnum::B)))
    );

    let closure = Closure::new(|_: (String, TupleEnum)| {});
    js_leak_closure(&closure, wasm_bindgen::memory());
}

#[wasm_bindgen_test]
fn part_kinds() {
    js_part_kinds();

    assert_eq!(
        js_wide_numbers((i64::MIN + 1, u128::MAX - 1, true, '🌍')),
        (i64::MAX, u128::MAX, false, '🌍')
    );
    assert_eq!(
        js_bytes((vec![1, 2, 3], Box::new([1.5, -2.0]))),
        (vec![3, 2, 1], vec![1.5, -2.0].into_boxed_slice())
    );
    let (point, points) = js_structs((TuplePoint { x: 1 }, vec![(TuplePoint { x: 2 }, 3)]));
    assert_eq!(point, TuplePoint { x: 2 });
    assert_eq!(points, [(TuplePoint { x: 2 }, 3)]);
    assert_eq!(
        js_enums((TupleEnum::B, None, TupleColor::Blue)),
        (TupleEnum::B, None, TupleColor::Blue)
    );
    assert_eq!(
        js_enums((TupleEnum::A, Some(TupleEnum::B), TupleColor::Red)),
        (TupleEnum::A, Some(TupleEnum::B), TupleColor::Red)
    );
}

#[wasm_bindgen_test]
fn lent_part_kinds() {
    let strings = ["a".to_string(), "bc".to_string()];
    assert_eq!(js_lent_slices((&[1, 2, 3], &strings, 4)), 13);
    assert_eq!(js_lent_elements(vec![("a", 1), ("b", 2)]), "a1b2");
    assert_eq!(js_lent_closure((&|n| n * 2, 21)), 42);
}

#[wasm_bindgen_test]
fn borrowed() {
    let handle = JsValue::from("h");
    let live = wasm_bindgen::externref_heap_live_count();
    let tuple = ("a".to_string(), 1, handle);
    assert_eq!(js_borrowed(&tuple), r#"["a",1,"h"]"#);
    // A borrowed tuple lends its parts, so they are all still Rust's.
    assert_eq!(wasm_bindgen::externref_heap_live_count(), live);
    assert_eq!(tuple, ("a".to_string(), 1, JsValue::from("h")));

    let nested = ((1, "a".to_string()), Some(("b".to_string(), 1.5)), "c");
    assert_eq!(js_borrowed_nested(&nested), r#"[[1,"a"],["b",1.5],"c"]"#);
    let nested = ((1, "a".to_string()), None, "c");
    assert_eq!(js_borrowed_nested(&nested), r#"[[1,"a"],null,"c"]"#);

    let pairs = [("a".to_string(), 1), ("b".to_string(), 2)];
    assert_eq!(js_borrowed_slice(&pairs), r#"[["a",1],["b",2]]"#);
    assert_eq!(js_borrowed_slice(&[]), "[]");
    assert_eq!(js_borrowed_optional(Some(&pairs[0])), r#"["a",1]"#);
    assert_eq!(js_borrowed_optional(None), "undefined");
    assert_eq!(pairs[0].0, "a");

    // What is lent is released by Rust alone.
    let big = [("a".repeat(200 * 1024), 1)];
    assert_flat(|| {
        js_borrowed_slice(&big);
        js_borrowed_optional(Some(&big[0]));
    });
}

#[wasm_bindgen_test]
fn generic_mono() {
    assert_eq!(js_mono((1u32, "a".to_string())), (1, "a".to_string()));
    assert_eq!(js_mono(((1u8, 2.5f64), (true,))), ((1, 2.5), (true,)));
    assert_eq!(js_mono(Some((1u32, 2u32))), Some((1, 2)));
    assert_eq!(js_mono(None::<(u32, u32)>), None);
    assert_eq!(
        js_mono_vec(vec![(1u32, "a".to_string()), (2, "b".to_string())]),
        [(1, "a".to_string()), (2, "b".to_string())]
    );
    assert_eq!(
        js_mono_part(("a".to_string(), vec![("b".to_string(), 1)])),
        ("a".to_string(), vec![("b".to_string(), 1)])
    );
    assert_eq!(js_mono_ref(&("a".to_string(), 1u32)), r#"["a",1]"#);
    assert_eq!(
        js_mono_slice(&[("a".to_string(), 1u32), ("b".to_string(), 2)]),
        r#"[["a",1],["b",2]]"#
    );
    assert_eq!(
        js_mono_callback((1u32, "a".to_string()), &|(n, s)| (s, n + 1)),
        ("a".to_string(), 2)
    );
}

#[wasm_bindgen_test]
fn more_part_kinds() {
    js_more_parts();
    let given: MoreKinds = (
        js_thing(),
        vec![vec![(1, "a".to_string())], vec![]],
        Nullable::Null,
        Some(vec![(1, 2)]),
        (
            TupleUnion::Pair((1, "p".to_string())),
            vec![TupleUnion::Red, TupleUnion::Count(2)],
        ),
    );
    let back = js_more_kinds(given);
    assert_eq!(back.1, vec![vec![(1, "a".to_string())], vec![]]);
    assert_eq!(back.2, Nullable::Null);
    assert_eq!(back.3, Some(vec![(1, 2)]));
    assert_eq!(back.4 .0, TupleUnion::Pair((1, "p".to_string())));
    assert_eq!(back.4 .1, [TupleUnion::Red, TupleUnion::Count(2)]);

    assert_eq!(js_owned_closure((Closure::new(|n| n * 2), 21)), 42);
}
