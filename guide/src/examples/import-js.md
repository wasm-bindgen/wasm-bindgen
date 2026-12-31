# Importing non-browser JS

[View full source code][code] or [view the compiled example online][online]

[online]: https://wasm-bindgen.github.io/wasm-bindgen/exbuild/import_js/
[code]: https://github.com/wasm-bindgen/wasm-bindgen/tree/master/examples/import_js

The `#[wasm_bindgen]` attribute can be used on `extern "C" { .. }` blocks to import
functionality from JS. This is how the `js-sys` and the `web-sys` crates are
built, but you can also use it in your own crate!

For this example, save the JavaScript file as `defined-in-js.js` next to the Rust
crate's `Cargo.toml`:

```js
// defined-in-js.js
{{#include ../../../examples/import_js/crate/defined-in-js.js}}
```

Import it from `src/lib.rs` as follows. The leading `/` in
`module = "/defined-in-js.js"` refers to the crate root, not the filesystem root:

```rust
{{#include ../../../examples/import_js/crate/src/lib.rs}}
```

When you build the example, `wasm-bindgen` copies the module into the generated
package's `snippets/` directory. The generated JavaScript imports that copy;
you don't need to serve the source file separately. See [JS snippets](../reference/js-snippets.html)
for more about packaging local modules.

You can also [explore the full list of ways to configure imports][attr]

[attr]: ../reference/attributes/on-js-imports/index.html
