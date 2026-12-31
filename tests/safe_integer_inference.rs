//! `SafeInteger` must not add comparison impls to `u64` / `i64`: a second
//! candidate breaks inference of `x == y.into()` in every dependent crate
//! (#5573).
//!
//! The `==` / `!=` checks are skipped with `serde-serialize`, since serde_json
//! adds its own `impl PartialEq<Value> for u64` (and `i64`), which makes
//! `x == y.into()` ambiguous regardless of wasm-bindgen.

use wasm_bindgen::SafeInteger;

#[test]
fn primitive_comparisons_infer_into() {
    let x: u64 = 10;
    let (lo, hi): (u32, u32) = (5, 20);
    assert!(x > lo.into());
    assert!(x >= lo.into());
    assert!(x < hi.into());
    assert!(x <= hi.into());
    #[cfg(not(feature = "serde-serialize"))]
    {
        assert!(x != lo.into());
        assert!(x == 10_u32.into());
    }

    let x: i64 = -10;
    let (lo, hi): (i32, i32) = (-20, 5);
    assert!(x > lo.into());
    assert!(x >= lo.into());
    assert!(x < hi.into());
    assert!(x <= hi.into());
    #[cfg(not(feature = "serde-serialize"))]
    {
        assert!(x != lo.into());
        assert!(x == (-10_i32).into());
    }
}

#[test]
fn safe_integer_comparisons() {
    let u = SafeInteger::from(10_000_u64);
    assert!(u > 9_999 && u < 10_001);
    assert!(u == 10_000);
    assert!(u == SafeInteger::from(10_000_u64));
    assert!(*u == 10_000 && 10_000 == u64::from(u));

    let i = SafeInteger::from(-10_i64);
    assert!(i > -11 && i < -9);
    assert!(i == -10);
    assert!(i < SafeInteger::from(0_i64));
}
