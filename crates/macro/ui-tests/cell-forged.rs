#![allow(coherence_leak_check)]

use wasm_bindgen::convert::{AbiCell, WasmAbi};

// A type's cell is a layout promise, which safe code can neither make nor
// take from another type.

struct Arbitrary(u32);

impl WasmAbi for Arbitrary {
    type Prim1 = u32;
    type Prim2 = ();
    type Prim3 = ();
    type Prim4 = ();
    type Cell = [u64; 4];

    fn split(self) -> (u32, (), (), ()) {
        (self.0, (), (), ())
    }

    fn join(prim: u32, _: (), _: (), _: ()) -> Self {
        Arbitrary(prim)
    }

    fn into_cell(self) -> [u64; 4] {
        [self.0.into(), 0, 0, 0]
    }

    fn from_cell(cell: [u64; 4]) -> Self {
        Arbitrary(cell[0] as u32)
    }
}

struct Borrowed(u64);

impl WasmAbi for Borrowed {
    type Prim1 = u64;
    type Prim2 = ();
    type Prim3 = ();
    type Prim4 = ();
    type Cell = <u32 as WasmAbi>::Cell;

    fn split(self) -> (u64, (), (), ()) {
        (self.0, (), (), ())
    }

    fn join(prim: u64, _: (), _: (), _: ()) -> Self {
        Borrowed(prim)
    }

    fn into_cell(self) -> Self::Cell {
        AbiCell::split(self.0 as u32)
    }

    fn from_cell(cell: Self::Cell) -> Self {
        Borrowed(cell.join().into())
    }
}

struct Paired(u32);

impl WasmAbi for Paired {
    type Prim1 = u32;
    type Prim2 = ();
    type Prim3 = ();
    type Prim4 = ();
    type Cell = <(u32, u32) as WasmAbi>::Cell;

    fn split(self) -> (u32, (), (), ()) {
        (self.0, (), (), ())
    }

    fn join(prim: u32, _: (), _: (), _: ()) -> Self {
        Paired(prim)
    }

    fn into_cell(self) -> Self::Cell {
        (self.0, 0u32).into_cell()
    }

    fn from_cell(cell: Self::Cell) -> Self {
        Paired(<(u32, u32)>::from_cell(cell).0)
    }
}

// A subtype is another type too.
struct Held<F>(u64, Option<F>);

impl WasmAbi for Held<fn(&'static u8)> {
    type Prim1 = u32;
    type Prim2 = ();
    type Prim3 = ();
    type Prim4 = ();
    wasm_bindgen::__wbindgen_abi_cell!();

    fn split(self) -> (u32, (), (), ()) {
        (self.0 as u32, (), (), ())
    }

    fn join(prim: u32, _: (), _: (), _: ()) -> Self {
        Held(prim.into(), None)
    }
}

impl WasmAbi for Held<for<'a> fn(&'a u8)> {
    type Prim1 = u64;
    type Prim2 = ();
    type Prim3 = ();
    type Prim4 = ();
    type Cell = AbiCell<Held<fn(&'static u8)>>;

    fn split(self) -> (u64, (), (), ()) {
        (self.0, (), (), ())
    }

    fn join(prim: u64, _: (), _: (), _: ()) -> Self {
        Held(prim, None)
    }

    fn into_cell(self) -> Self::Cell {
        AbiCell::split(Held(self.0, None))
    }

    fn from_cell(cell: Self::Cell) -> Self {
        Held(cell.join().0, None)
    }
}

fn main() {}
