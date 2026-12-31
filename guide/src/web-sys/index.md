# The `web-sys` Crate

[The `web-sys` crate][web-sys] provides raw `wasm-bindgen` imports for all of the Web's
APIs. This includes:

* `window.fetch`
* `Node.prototype.appendChild`
* WebGL
* WebAudio
* and many more!

It's sort of like the `libc` crate, but for the Web.

It does *not* include the JavaScript APIs that are guaranteed to exist in all
standards-compliant ECMAScript environments, such as `Array`, `Date`, and
`eval`. Bindings for these APIs can be found in [the `js-sys` crate][js-sys].

## API Documentation

[**Read the `web-sys` API documentation here!**][api]

## Reading Nested Return Types

The signatures in `web-sys` are generated from WebIDL declarations. For
example, `Window::get_computed_style` returns
`Result<Option<CssStyleDeclaration>, JsValue>`. The corresponding WebIDL
declaration used to generate `web-sys` marks the method with `[Throws]` and
its return type as `CSSStyleDeclaration?`.
The generator handles these independently: a caught JavaScript exception is
represented by [`Result`](../reference/types/result.md), while the nullable
return type is represented by [`Option`](../reference/types/option.md).

* `Ok(Some(style))`: the call returned a style object.
* `Ok(None)`: the call returned `null` or `undefined` without throwing.
* `Err(error)`: the call threw a JavaScript value, captured as `JsValue`.

The inner `Option` reflects the nullable type in the WebIDL declaration; it
is not a feature-detection mechanism for browsers missing the method. The
signature tells you which outcomes the binding can represent, not whether
a particular browser actually returns an empty value. Consult the underlying
Web API's documentation for the circumstances in which it throws or returns
an empty value, and check API availability separately if needed.

[api]: https://wasm-bindgen.github.io/wasm-bindgen/api/web_sys/
[js-sys]: https://crates.io/crates/js-sys
[web-sys]: https://crates.io/crates/web-sys
