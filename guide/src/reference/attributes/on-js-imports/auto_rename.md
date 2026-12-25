# `auto_rename`

The `auto_rename` attribute on an `extern "C"` block binds its `snake_case`
functions to `camelCase` JavaScript names, so that they don't each need a
[`js_name`](js_name.html):

```rust
#[wasm_bindgen(auto_rename)]
extern "C" {
    type Document;

    // `document.createElement(name)`
    #[wasm_bindgen(method)]
    fn create_element(this: &Document, name: &str) -> Element;

    // `document.documentElement`
    #[wasm_bindgen(method, getter)]
    fn document_element(this: &Document) -> Element;

    // An explicit `js_name` is used as it is: `document.createElement(name, options)`
    #[wasm_bindgen(method, js_name = createElement)]
    fn create_element_with_options(this: &Document, name: &str, options: &JsValue) -> Element;
}
```

The attribute goes on the block, not on the functions inside it. The names in
`getter = name` and `setter = name` are also used as they are.

Leading and trailing underscores are kept, so `_foo_bar` binds to `_fooBar`. A
word that starts with a digit joins without a separator, so `to_2d_array` binds
to `to2dArray`.

Function names that aren't `snake_case`, have consecutive underscores
(`foo__bar`) or have non-ASCII characters, and the names of types and statics,
are not changed.

See also [`auto_rename` for exports](../on-rust-exports/auto_rename.html).
