# Supported Rust Types and their JavaScript Representations

This section provides an overview of all the types that `wasm-bindgen` can send
and receive across the WebAssembly ABI boundary, and how they translate into
JavaScript.

Read the parameter and return-value columns from the Rust function signature:

- For an exported Rust function, JavaScript supplies the arguments and receives
  the return value.
- For a JavaScript function imported in an `extern "C"` block, Rust supplies
  the arguments and receives the return value.

The call directions do not imply that every type is supported for both imports
and exports.

The [Hello, World! example](../examples/hello-world.md) shows both directions
for a `&str` parameter: JavaScript calls the Rust export `greet`, which in turn
calls the imported JavaScript function `alert`.

Many core JavaScript types support [generic type parameters](./types/js-sys.md) using type erasure, allowing you to work with typed collections like `Array<T>`, `Promise<T>`, `Map<K, V>`, and more.

Each page's table says whether the type is accepted inside `Option`. How
`None`, `undefined` and `null` then map across the boundary is described on
the [`Option<T>`](./types/option.md) page, and
[`Nullable<T>`](./types/nullable.md) is accepted wherever `Option<T>` is for a
`T | null` value, with `Nullable<Option<T>>` for `T | null | undefined`.
