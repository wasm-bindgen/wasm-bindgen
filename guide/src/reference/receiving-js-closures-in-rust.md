# Receiving JavaScript Closures in Exported Rust Functions

When JavaScript passes a callback to an exported Rust function, accept it as a
`js_sys::Function`. A bare Rust function pointer such as `fn(u32)` is not a
JavaScript function object and cannot receive that callback.

For example, we can wrap a `Vec<u32>` in a new type, export it to JavaScript,
and invoke a JavaScript closure on each member of the `Vec`:

```rust
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct VecU32 {
    xs: Vec<u32>,
}

#[wasm_bindgen]
impl VecU32 {
    pub fn each(&self, f: &js_sys::Function) {
        let this = JsValue::null();
        for &x in &self.xs {
            let x = JsValue::from(x);
            let _ = f.call1(&this, &x);
        }
    }
}
```

In `f.call1(&this, &x)`, `this` is the JavaScript receiver and `x` is the one
argument passed to the callback. The `1` in the method name counts the callback
arguments, not the receiver.
