# Exported `struct Whatever` Rust Types

| `T` parameter | `&T` parameter | `&mut T` parameter | `T` return value | `Option<T>` parameter | `Option<T>` return value | JavaScript representation |
|:---:|:---:|:---:|:---:|:---:|:---:|:---:|
| Yes | Yes | Yes | Yes | Yes | Yes | Instances of a `wasm-bindgen`-generated JavaScript `class Whatever { ... }` |

> **Note**: Public fields implementing `Copy` have automatically generated getters/setters.
> To generate getters/setters for non-`Copy` public fields, use `#[wasm_bindgen(getter_with_clone)]` for the struct
> or [implement getters/setters manually](https://wasm-bindgen.github.io/wasm-bindgen/reference/attributes/on-rust-exports/getter-and-setter.html).

Passing an instance by value (`T` or `Option<T>` parameter) moves it into
Rust: the value is not copied, and the JavaScript object is left empty, as if
`.free()` had been called on it. Any later use of that object, whether passing
it to another function or accessing its fields and methods, throws an error
(`Attempt to use a moved value` when built with `--debug`, `null pointer
passed to rust` otherwise). Passing by reference (`&T` or `&mut T`) leaves the
JavaScript object usable.

Exported functions can use [generic JavaScript types](./js-sys.md) with concrete type parameters (like `Promise<Number>`), but cannot have their own generic type parameters.

## Returning borrowed data

A `&self` or `&mut self` method can return a `&[T]` or `&str` borrowed from
`self`, so you don't need to clone the data into a `Vec<T>` or `String`:

```rust
#[wasm_bindgen]
impl Image {
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}
```

JavaScript always gets a copy: a fresh typed array, string or `Array`, not a
view of the Wasm memory. The copy is made before the method returns to its
caller, so later changes to the object, or `.free()`, don't affect it. If
JavaScript frees or consumes the object during the call itself (for example,
from a callback), the method drops the object and throws an ownership error
instead of returning dangling memory. `T` can be any element type that a `&[T]`
argument to an imported function accepts, such as numbers, `JsValue`, `&str`,
`String` and `bool`.

The method must be sync and the lifetime must be elided (`&[T]` or `&'_ [T]`),
so the data borrows from `self` and not from an argument. `async` and
[`jspi`](../jspi.md) methods can't return borrowed data, because their
JavaScript reads the return value after other code could change or free the
object. `&mut [T]` and other references can't be returned.

## Example Rust Usage

```rust
{{#include ../../../../examples/guide-supported-types-examples/src/exported_types.rs}}
```

## Example JavaScript Usage

```js
{{#include ../../../../examples/guide-supported-types-examples/exported_types.js}}
```
