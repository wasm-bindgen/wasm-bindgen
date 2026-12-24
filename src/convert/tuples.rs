//! A tuple crosses as a JS array of its parts, `[a, b]`. In a signature it is
//! one pointer word to a heap cell, and its cell is the `#[repr(C)]` record
//! of its parts' cells, which a sequence or another tuple stores inline.
//!
//! A borrowed tuple lends each of its parts, as a slice lends its elements:
//! `&(A, B)` crosses as `(&A, &B)` does, in a cell that JS frees.

use alloc::boxed::Box;

use crate::__rt::WasmWord;
use crate::convert::{
    CellOf, FromWasmAbi, IntoWasmAbi, MaybeFromWasmAbi, MaybeIntoWasmAbi, RefIntoWasmAbi,
    TryFromJsValue, WasmAbi,
};
use crate::describe::{inform, WasmDescribe, TUPLE};
use crate::JsValue;

type Word = <WasmWord as WasmAbi>::Prim1;

fn spill<A: WasmAbi>(abi: A) -> (Word, (), (), ()) {
    let cell = Box::into_raw(Box::new(abi.into_cell()));
    WasmWord::from_usize(cell as usize).split()
}

fn unspill<A: WasmAbi>(ptr: Word) -> A {
    let cell = WasmWord::join(ptr, (), (), ()).into_usize() as *mut A::Cell;
    // SAFETY: `ptr` is a cell `spill` boxed, or JS allocated at the cell's
    // layout, for Rust to own.
    A::from_cell(*unsafe { Box::from_raw(cell) })
}

/// The ABI of an optional tuple: the address of its cell, null for `None`.
#[doc(hidden)]
pub struct MaybeTuple<A>(Option<A>);

impl<A: WasmAbi<Prim1 = Word, Prim2 = (), Prim3 = (), Prim4 = ()>> WasmAbi for MaybeTuple<A> {
    type Prim1 = Word;
    type Prim2 = ();
    type Prim3 = ();
    type Prim4 = ();

    #[inline]
    fn split(self) -> (Word, (), (), ()) {
        match self.0 {
            Some(abi) => abi.split(),
            None => WasmWord::from_usize(0).split(),
        }
    }

    #[inline]
    fn join(ptr: Word, _: (), _: (), _: ()) -> Self {
        if WasmWord::join(ptr, (), (), ()).into_usize() == 0 {
            MaybeTuple(None)
        } else {
            MaybeTuple(Some(A::join(ptr, (), (), ())))
        }
    }

    crate::__wbindgen_abi_cell!();
}

macro_rules! tuples {
    ($($cell:ident($($t:ident $i:tt)*) $n:literal)*) => ($(
        /// A tuple's cell: the `#[repr(C)]` record of its parts' cells, which
        /// rustc lays out as the CLI does.
        #[doc(hidden)]
        #[repr(C)]
        pub struct $cell<$($t),*>($(pub(crate) $t),*);

        // SAFETY: the CLI lays out a tuple's cell as the `#[repr(C)]` record
        // of its parts' cells, which are each a `CellOf` their part.
        unsafe impl<$($t: WasmAbi),*> CellOf<($($t,)*)> for $cell<$($t::Cell),*> {}

        impl<$($t: WasmAbi),*> WasmAbi for ($($t,)*) {
            type Prim1 = Word;
            type Prim2 = ();
            type Prim3 = ();
            type Prim4 = ();
            type Cell = $cell<$($t::Cell),*>;

            /// Spills to a heap cell, which `join` (or the JS glue) frees.
            fn split(self) -> (Word, (), (), ()) {
                spill(self)
            }

            fn join(ptr: Word, _: (), _: (), _: ()) -> Self {
                unspill(ptr)
            }

            #[inline]
            fn into_cell(self) -> Self::Cell {
                $cell($(self.$i.into_cell()),*)
            }

            #[inline]
            fn from_cell(cell: Self::Cell) -> Self {
                ($($t::from_cell(cell.$i),)*)
            }
        }

        impl<$($t: WasmDescribe),*> WasmDescribe for ($($t,)*) {
            #[cfg_attr(wasm_bindgen_unstable_test_coverage, coverage(off))]
            fn describe() {
                inform(TUPLE);
                inform($n);
                $($t::describe();)*
            }
        }

        impl<$($t: IntoWasmAbi),*> IntoWasmAbi for ($($t,)*) {
            type Abi = ($($t::Abi,)*);

            #[inline]
            fn into_abi(self) -> Self::Abi {
                ($(self.$i.into_abi(),)*)
            }
        }

        impl<$($t: FromWasmAbi),*> FromWasmAbi for ($($t,)*) {
            type Abi = ($($t::Abi,)*);

            /// A throw runs no destructors, so a rejected part is thrown only
            /// once the others are dropped.
            #[inline]
            unsafe fn from_abi(js: Self::Abi) -> Self {
                match Self::try_from_abi(js) {
                    Ok(tuple) => tuple,
                    Err(msg) => crate::throw_str(msg),
                }
            }

            /// Every part is received whether or not one before it was
            /// rejected, as Rust owns them all.
            #[inline]
            unsafe fn try_from_abi(js: Self::Abi) -> Result<Self, &'static str> {
                let parts = ($($t::try_from_abi(js.$i),)*);
                Ok(($(parts.$i?,)*))
            }
        }

        impl<$($t: IntoWasmAbi),*> MaybeIntoWasmAbi for ($($t,)*) {
            type MaybeAbi = MaybeTuple<Self::Abi>;

            #[inline]
            fn into_maybe_abi(self) -> Self::MaybeAbi {
                MaybeTuple(Some(self.into_abi()))
            }

            #[inline]
            fn none() -> Self::MaybeAbi {
                MaybeTuple(None)
            }
        }

        impl<$($t: RefIntoWasmAbi),*> IntoWasmAbi for &($($t,)*) {
            type Abi = ($($t::Abi,)*);

            #[inline]
            fn into_abi(self) -> Self::Abi {
                ($(self.$i.ref_into_abi(),)*)
            }
        }

        impl<$($t: RefIntoWasmAbi),*> MaybeIntoWasmAbi for &($($t,)*) {
            type MaybeAbi = MaybeTuple<Self::Abi>;

            #[inline]
            fn into_maybe_abi(self) -> Self::MaybeAbi {
                MaybeTuple(Some(self.into_abi()))
            }

            #[inline]
            fn none() -> Self::MaybeAbi {
                MaybeTuple(None)
            }
        }

        impl<$($t: FromWasmAbi),*> MaybeFromWasmAbi for ($($t,)*) {
            type MaybeAbi = MaybeTuple<Self::Abi>;

            #[inline]
            unsafe fn from_maybe_abi(js: Self::MaybeAbi) -> Self {
                Self::from_abi(js.0.unwrap())
            }

            #[inline]
            unsafe fn try_from_maybe_abi(js: Self::MaybeAbi) -> Result<Self, &'static str> {
                Self::try_from_abi(js.0.unwrap())
            }

            #[inline]
            fn is_none(js: &Self::MaybeAbi) -> bool {
                js.0.is_none()
            }
        }

        impl<$($t),*> From<($($t,)*)> for JsValue
        where
            ($($t,)*): IntoWasmAbi,
        {
            fn from(tuple: ($($t,)*)) -> Self {
                crate::__rt::wbg_cast(tuple)
            }
        }

        impl<$($t: TryFromJsValue),*> TryFromJsValue for ($($t,)*) {
            fn try_from_js_value_ref(value: &JsValue) -> Option<Self> {
                if !crate::__wbindgen_is_array(value) {
                    return None;
                }
                let get = |key: u32| {
                    crate::__wbindgen_reflect_get(value, &JsValue::from_f64(key.into()))
                };
                let len = crate::__wbindgen_reflect_get(value, &JsValue::from_str("length"));
                if len.as_f64()? != $n as f64 {
                    return None;
                }
                Some(($($t::try_from_js_value(get($i)).ok()?,)*))
            }
        }
    )*)
}

tuples! {
    TupleCell1(A 0) 1
    TupleCell2(A 0 B 1) 2
    TupleCell3(A 0 B 1 C 2) 3
    TupleCell4(A 0 B 1 C 2 D 3) 4
    TupleCell5(A 0 B 1 C 2 D 3 E 4) 5
    TupleCell6(A 0 B 1 C 2 D 3 E 4 F 5) 6
    TupleCell7(A 0 B 1 C 2 D 3 E 4 F 5 G 6) 7
    TupleCell8(A 0 B 1 C 2 D 3 E 4 F 5 G 6 H 7) 8
}
