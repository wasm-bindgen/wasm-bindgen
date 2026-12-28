extern crate wasm_bindgen;

use wasm_bindgen::SafeInteger;

#[test]
fn u64_comparison_infers_into_target() {
    let x: u64 = 10;
    let y: u32 = 5;
    assert!(x > y.into());
    assert!(x >= y.into());
    assert!(x != y.into());

    let big: u32 = 20;
    assert!(x < big.into());
    assert!(x <= big.into());

    let eq: u32 = 10;
    assert!(x == eq.into());
}

#[test]
fn i64_comparison_infers_into_target() {
    let x: i64 = 10;
    let y: i32 = -5;
    assert!(x > y.into());
    assert!(x >= y.into());
    assert!(x != y.into());

    let big: i32 = 20;
    assert!(x < big.into());
    assert!(x <= big.into());

    let eq: i32 = 10;
    assert!(x == eq.into());
}

#[test]
fn safe_integer_comparisons_still_work() {
    let u = SafeInteger::from(10_000_u64);
    assert!(u > 9_999);
    assert!(u < 10_001);
    assert_eq!(u, 10_000);
    assert_eq!(u, SafeInteger::from(10_000_u64));

    let i = SafeInteger::from(-10_i64);
    assert!(i > -11);
    assert!(i < -9);
    assert_eq!(i, -10);
    assert_eq!(i, SafeInteger::from(-10_i64));
}
