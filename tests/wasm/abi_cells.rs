//! An ABI's default cell is the record of its primitives, and
//! `WasmDescribe::ABI_TRANSPARENT` marks types whose in-memory layout matches
//! their in-place JS element.

use std::mem::{align_of, size_of, MaybeUninit};

use wasm_bindgen::convert::{AbiCell, WasmAbi, WasmSlice};
use wasm_bindgen::describe::WasmDescribe;
use wasm_bindgen::prelude::*;
use wasm_bindgen_test::*;

/// An ABI that stores the record of its primitives.
struct Flat(u32, f64);

impl WasmAbi for Flat {
    type Prim1 = u32;
    type Prim2 = f64;
    type Prim3 = ();
    type Prim4 = ();

    fn split(self) -> (u32, f64, (), ()) {
        (self.0, self.1, (), ())
    }

    fn join(a: u32, b: f64, _: (), _: ()) -> Self {
        Flat(a, b)
    }

    wasm_bindgen::__wbindgen_abi_cell!();
}

#[wasm_bindgen]
extern "C" {
    type ImportedHandle;
}

#[wasm_bindgen_test]
fn default_cells_round_trip() {
    assert_eq!(
        (
            size_of::<<Flat as WasmAbi>::Cell>(),
            align_of::<<Flat as WasmAbi>::Cell>(),
        ),
        (16, 8)
    );
    let cell: AbiCell<Flat> = Flat(7, 1.5).into_cell();
    let Flat(a, b) = Flat::from_cell(cell);
    assert_eq!((a, b), (7, 1.5));

    let slice = WasmSlice::from_usize(12, 34);
    let slice_roundtrip = WasmSlice::from_cell(slice.into_cell());
    assert_eq!(
        (
            slice_roundtrip.ptr.into_usize(),
            slice_roundtrip.len.into_usize()
        ),
        (12, 34)
    );

    let wide: u128 = 0x0123_4567_89ab_cdef_fedc_ba98_7654_3210;
    assert_eq!(u128::from_cell(wide.into_cell()), wide);
}

#[wasm_bindgen_test]
fn abi_transparent_flags() {
    assert!(<u8 as WasmDescribe>::ABI_TRANSPARENT.get());
    assert!(<f64 as WasmDescribe>::ABI_TRANSPARENT.get());
    assert!(<usize as WasmDescribe>::ABI_TRANSPARENT.get());
    assert!(<JsValue as WasmDescribe>::ABI_TRANSPARENT.get());
    assert!(<JsError as WasmDescribe>::ABI_TRANSPARENT.get());
    assert!(<ImportedHandle as WasmDescribe>::ABI_TRANSPARENT.get());
    assert!(<MaybeUninit<u32> as WasmDescribe>::ABI_TRANSPARENT.get());

    assert!(!<bool as WasmDescribe>::ABI_TRANSPARENT.get());
    assert!(!<char as WasmDescribe>::ABI_TRANSPARENT.get());
    assert!(!<u128 as WasmDescribe>::ABI_TRANSPARENT.get());
    assert!(!<String as WasmDescribe>::ABI_TRANSPARENT.get());
    assert!(!<MaybeUninit<bool> as WasmDescribe>::ABI_TRANSPARENT.get());
}
