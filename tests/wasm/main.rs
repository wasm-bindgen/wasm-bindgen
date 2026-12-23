#![cfg(any(
    all(target_arch = "wasm32", target_os = "unknown"),
    target_arch = "wasm64"
))]
#![cfg_attr(target_arch = "wasm64", feature(simd_wasm64))]
#![allow(renamed_and_removed_lints)] // clippy::drop_ref will be renamed to drop_ref
#![allow(clippy::drop_ref, clippy::drop_non_drop)]

extern crate js_sys;
extern crate wasm_bindgen;
extern crate wasm_bindgen_test;
extern crate wasm_bindgen_test_crate_a;
extern crate wasm_bindgen_test_crate_b;

#[cfg(feature = "serde-serialize")]
#[macro_use]
extern crate serde_derive;

use wasm_bindgen::prelude::*;

#[path = "3944.rs"]
pub mod _3944;
pub mod abi_cells;
pub mod api;
pub mod arg_leaks;
pub mod arg_names;
pub mod async_abi_returns;
pub mod async_import;
pub mod async_vecs;
pub mod bigint;
pub mod char;
pub mod classes;
pub mod closures;
pub mod comments;
pub mod duplicate_deps;
pub mod duplicates;
pub mod element_matrix;
pub mod enum_vecs;
pub mod enums;
#[path = "final.rs"]
pub mod final_;
pub mod free_accessors;
pub mod futures;
pub mod gc;
pub mod generic_import_args;
pub mod generic_import_async;
pub mod generic_import_bounds;
pub mod generic_import_class_generics;
pub mod generic_import_lifetime;
pub mod generic_import_methods;
pub mod generic_import_ref;
pub mod generics;
pub mod getters_and_setters;
pub mod ignore;
pub mod import_class;
pub mod import_type_eq;
pub mod imports;
pub mod inheritance;
pub mod inner_self;
pub mod intrinsics;
pub mod is_type_of;
pub mod js_keywords;
pub mod js_namespace_exports;
pub mod js_objects;
pub mod js_vec;
pub mod jscast;
pub mod link_to;
pub mod macro_rules;
pub mod math;
pub mod memory_growth;
pub mod no_shims;
pub mod node;
pub mod nullable;
pub mod nullable_elements;
pub mod nullable_type;
pub mod option;
pub mod option_null;
pub mod optional_primitives;
pub mod primitive_refs;
pub mod primitive_union_traits;
pub mod reexport;
pub mod rejected_values;
pub mod result;
pub mod result_jserror;
pub mod rethrow;
pub mod same_name_items;
pub mod should_panic;
pub mod simple;
pub mod slice;
pub mod slice_elements;
pub mod slice_jsvalue;
pub mod slice_modes;
pub mod slice_to_array;
pub mod staged_vectors;
pub mod static_string;
pub mod string_vecs;
pub mod struct_vecs;
pub mod structural;
pub mod third_party_abi;
pub mod truthy_falsy;
pub mod try_from_js_value;
#[cfg(all(panic = "unwind", feature = "std"))]
pub mod unwind;
pub mod usize;
pub mod validate_prt;
pub mod variadic;
pub mod vec_elements;
pub mod vendor_prefix;
#[cfg(target_arch = "wasm64")]
pub mod wasm64;

// should not be executed
#[wasm_bindgen(start)]
fn start() {
    panic!();
}
