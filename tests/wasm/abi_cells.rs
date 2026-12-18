//! An ABI's default cell is the record of its primitives, which a sequence
//! stores one of per element.

use std::mem::{align_of, size_of};

use wasm_bindgen::convert::{FromWasmAbi, IntoWasmAbi, WasmAbi, WasmSlice};
use wasm_bindgen::describe::WasmDescribe;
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

struct Sample(u32, f64);

impl WasmDescribe for Sample {
    fn describe() {}
}

impl IntoWasmAbi for Sample {
    type Abi = Flat;

    fn into_abi(self) -> Flat {
        Flat(self.0, self.1)
    }
}

impl FromWasmAbi for Sample {
    type Abi = Flat;

    unsafe fn from_abi(js: Flat) -> Self {
        Sample(js.0, js.1)
    }
}

#[wasm_bindgen_test]
fn default_cells_round_trip_as_a_sequence() {
    assert_eq!(
        (
            size_of::<<Flat as WasmAbi>::Cell>(),
            align_of::<<Flat as WasmAbi>::Cell>()
        ),
        (16, 8)
    );
    let slice = WasmSlice::encode_owned(
        vec![Sample(1, 0.5), Sample(2, 1.5)].into_boxed_slice(),
        Sample::into_abi,
    );
    let decoded = unsafe { slice.try_decode::<Sample>() }.unwrap();
    let decoded: Vec<_> = decoded.iter().map(|s| (s.0, s.1)).collect();
    assert_eq!(decoded, [(1, 0.5), (2, 1.5)]);
}
