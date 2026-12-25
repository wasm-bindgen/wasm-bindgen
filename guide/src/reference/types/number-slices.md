# Number Slices: `[u8]`, `[i8]`, `[u16]`, `[i16]`, `[u32]`, `[i32]`, `[u64]`, `[i64]`, `[f32]`, `[f64]`, `[MaybeUninit<u8>]`, `[MaybeUninit<i8>]`, `[MaybeUninit<u16>]`, `[MaybeUninit<i16>]`, `[MaybeUninit<u32>]`, `[MaybeUninit<i32>]`, `[MaybeUninit<u64>]`, `[MaybeUninit<i64>]`, `[MaybeUninit<f32>]`, and `[MaybeUninit<f64>]`

| `T` parameter | `&T` parameter | `&mut T` parameter | `T` return value | `Option<&T>` parameter | `Option<T>` return value | JavaScript representation |
|:---:|:---:|:---:|:---:|:---:|:---:|:---:|
| No | Yes | Yes | No | No | No | A JavaScript `TypedArray` of the appropriate type (`Int32Array`, `Uint8Array`, etc) |

- **JavaScript calling exported Rust:** The elements are copied into Wasm
  memory. A shared slice also accepts a plain array of numbers (or of
  `bigint`s for the 64-bit integer types). A mutable slice requires a typed
  array: when the call returns, changes are copied back into that array.
- **Rust calling imported JavaScript:** By default, JavaScript receives a
  typed-array view of the slice in Wasm memory, not a copy. Use the view only
  during the call. For a shared slice, see the [`slice` import
  attribute](../attributes/on-js-imports/slice.md) for alternatives if
  JavaScript needs to keep the data.

> **Note:** Numeric `MaybeUninit<T>` can always be assumed to be initialized
> upon transmission from Rust to JS and vice-versa. However, uninitialized
> values coming from Rust might contain unspecified values.

## Example Rust Usage

```rust
{{#include ../../../../examples/guide-supported-types-examples/src/number_slices.rs}}
```

## Example JavaScript Usage

```js
{{#include ../../../../examples/guide-supported-types-examples/number_slices.js}}
```
