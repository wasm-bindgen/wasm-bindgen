# Tuples

| `T` parameter | `&T` parameter | `&mut T` parameter | `T` return value | `Option<T>` parameter | `Option<T>` return value | JavaScript representation |
|:---:|:---:|:---:|:---:|:---:|:---:|:---:|
| Yes | No | No | Yes | Yes | Yes | A JavaScript `Array` of the tuple's parts |

A tuple of one to eight parts crosses as a JavaScript array holding one value
per part, `(A, B)` as `[a, b]`, typed `[A, B]` in TypeScript. Each part is
converted the same way a single value of its type is, so a part can be any
type that can be passed on its own, including another tuple, a `Vec`, or an
`Option`:

```rust
#[wasm_bindgen]
pub fn bounds(points: Vec<(f64, f64)>) -> Option<((f64, f64), (f64, f64))> {
    // ...
}
```

```ts
export function bounds(points: [number, number][]): [[number, number], [number, number]] | undefined;
```

A tuple is passed by value: the array JS receives is a fresh one, and Rust
keeps no reference to the array it is given. The array JS passes must have
exactly as many values as the tuple has parts, and anything else throws.

A tuple can't be passed by reference, but a tuple passed to an imported JS
function can hold parts that are, such as `(&str, &JsValue)`. The types that
can't be an element of a [`Vec`](./boxed-slices.md) can't be a part either.

`()` isn't a tuple of no parts here: a function returning it returns
`undefined`.
