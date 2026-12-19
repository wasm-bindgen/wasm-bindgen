# `wasm-bindgen` Change Log
--------------------------------------------------------------------------------

## Unreleased

### Added

* Added `wasm_bindgen::ExportedClass`, which every exported struct
  implements: its `js_class()` returns the JS class the struct is exported
  as, so Rust can pass the class to JS or change it, such as its prototype
  chain.
  [#5536](https://github.com/wasm-bindgen/wasm-bindgen/pull/5536)

* Added `--source-map`, which writes a source map of the Wasm file built from
  its DWARF, with the scopes of inlined calls, and `--source-map-url` to set
  the URL recorded in its `sourceMappingURL` custom section.
  [#5495](https://github.com/wasm-bindgen/wasm-bindgen/pull/5495)

* Added `--source-map-variables`, which with `--source-map` also lists each
  function's parameters and variables in the source map's scopes, with how to
  read their values in a paused frame, so Chrome's developer tools can show
  them. Only full DWARF (`debug = 2`) describes variables.
  [#5530](https://github.com/wasm-bindgen/wasm-bindgen/pull/5530)

* `wasm_bindgen::handler::set_on_abort` now fires on Emscripten: the generated
  glue hooks `Module.onAbort` at startup (wrapping an embedder-provided one,
  which still runs afterwards) and calls the registered handler from it on
  the instance's first abort, regardless of the panic strategy, including
  `panic=abort` panics and `std::process::abort()`.
  [#5470](https://github.com/wasm-bindgen/wasm-bindgen/pull/5470)

* A unit variant of a string enum or a dynamic union may have a boolean or
  number literal as its value as well as a string, as in
  `enum Mode { True = true, X = "x", Zero = 0 }`, which is `true | "x" | 0`
  in TypeScript. An enum of integers alone is still a C-style enum.
  [#5514](https://github.com/wasm-bindgen/wasm-bindgen/pull/5514)

* Under `js_sys_unstable_apis`, `Date::new_with_value` creates a `Date`
  from a time value or a date string (`impl JsNumberOrStringLike`), and
  `ArrayBuffer` converts to and from bytes: `ArrayBuffer::to_vec`,
  `From<&[u8]>` and `From<Vec<u8>>` for `ArrayBuffer`, and
  `From<ArrayBuffer>` / `From<&ArrayBuffer>` for `Vec<u8>`.
  [#5446](https://github.com/wasm-bindgen/wasm-bindgen/pull/5446)

* Added the `#[wasm_bindgen(no_from_js_value)]` attribute for imported types,
  which omits the generated unchecked `From<JsValue>` impl so that a type can
  provide its own.
  [#5446](https://github.com/wasm-bindgen/wasm-bindgen/pull/5446)

* `#[wasm_bindgen(is_type_of = ...)]` on an imported type also takes a test
  of the value that runs as one call into JS, for a type JS has no class for.
  It is written as a TypeScript type: an object type whose properties only
  have to be there or are equal to literals, optionally a class the value is
  an instance of, and alternatives of these, as in
  `is_type_of = { body, bodyUsed }`,
  `is_type_of = web_sys::DomException & { name: "AbortError" }` and
  `is_type_of = { kind: "fail" } | { kind: "fatal", code: 1 | 2 }`. A class is
  the Rust path of an imported type, and is the JS class that the declaration
  of that type imports, in whichever `extern` block the test is written.
  Being the type's `JsCast::is_type_of`, it is how `dyn_into`, `dyn_ref` and
  the variants of a dynamic union tell such a type from others. A value that
  was a Rust block of a name, `is_type_of = { f }`, now reads as the test of
  a property `f`: the function is written `is_type_of = f`.
  [#5532](https://github.com/wasm-bindgen/wasm-bindgen/pull/5532)

* The type of a property in an `is_type_of` test that runs in JS may also be
  `string`, `number`, `boolean` or `bigint` for what `typeof` tells, `any[]`
  for `Array.isArray`, the Rust path of an imported type whose JS class the
  property is an instance of, and a union of these and of literals, as in
  `is_type_of = { role: "user", content: string | any[], sent: js_sys::Date }`.
  [#5533](https://github.com/wasm-bindgen/wasm-bindgen/pull/5533)

* `#[wasm_bindgen(is_type_of = ...)]` is also an attribute of a tuple variant
  of a dynamic union, which is then read by that test in place of the test of
  its type. It tells apart two types of a union whose own tests both pass, as
  in `#[wasm_bindgen(is_type_of = { content: any[] })] Message(Message)` ahead
  of `EasyMessage(EasyMessage)`. A class in it is the Rust path of an imported
  type, as it is in the test of a type.
  [#5533](https://github.com/wasm-bindgen/wasm-bindgen/pull/5533)

* `Vec<T>` and `Box<[T]>` cross for every `T` that crosses on its own, and
  `&[T]` as an imported function's argument for every `T` whose `&T` does,
  by the element's own `IntoWasmAbi` / `FromWasmAbi`. `Vec<Option<T>>`, `Vec<Nullable<T>>`,
  `Vec<Vec<T>>` and vectors of types with hand-written conversions newly
  cross, in arguments, returns and `JsValue::from`, and `&[Closure<T>]` as
  an imported function's argument. A borrowed slice of numbers held by a
  sequence, such as each `&[u8]` of a `Vec<&[u8]>`, reaches JS as a copy
  and never as a view of wasm memory. A borrowed vector (`&Vec<T>`,
  `&Box<[T]>`) is an imported function's argument too, reaching JS as a
  copy, as the vector does, and may be optional (`Option<&Vec<T>>`). A
  reference that a borrowed sequence holds is lent as itself, so `&[&T]`
  and `&[&[T]]` cross wherever `&T` does, to any depth, and `&[Option<&T>]`
  where `Option<&T>` does, and a slice of numbers behind a second reference
  (`&&[u8]`) is a copy as a nested one is. Three elements don't cross: `()`, which crosses
  as nothing, a `&mut [T]`, whose copy JS's writes would never leave, and a
  borrowed closure (`&dyn Fn()`) in a value Rust returns or converts with
  `JsValue::from`, which outlives the call it is lent for.
  [#5471](https://github.com/wasm-bindgen/wasm-bindgen/pull/5471)

* A dynamic-union enum is a `Vec<T>` / `Box<[T]>` element in both
  directions, crossing as a JS array whose elements are each converted as a
  single value is, and typed as `Union[]`.
  [#5471](https://github.com/wasm-bindgen/wasm-bindgen/pull/5471)

* A dynamic-union enum is lent to an imported function, as `&Union`,
  `Option<&Union>` or an element of a `&[Union]`, where each of its
  payloads can be lent, which an exported struct can't. JS is given a fresh
  value for each.
  [#5484](https://github.com/wasm-bindgen/wasm-bindgen/pull/5484)

* `experimental_generic_mono` imports emit one binding per wire format: an
  owned `String`, `Option<String>`, `JsValue` or imported type argument is
  passed borrowed and dropped in Rust after the call, so `"a"`, `&s` and `s`
  share one binding, and instantiations that differ only in a handle's
  TypeScript type share one too. The per-binding `// generic import` comments
  are only emitted under `--keep-debug`. Such imports also take
  `Option<&T>` arguments under a `T: MaybeRefIntoWasmAbi` bound, which
  covers `&T` too,
  `?Sized` type parameters named only behind a reference (`key: &Q` with
  `K: Borrow<Q>`), and raw identifiers as argument and function names, and
  keep argument-position `impl Trait` in the public signature, so it is left
  out of a turbofish as in any Rust function.
  [#5440](https://github.com/wasm-bindgen/wasm-bindgen/pull/5440)

* A `slice` or `vec` mode written on an `experimental_generic_mono` argument
  whose type is generic as a whole (`T`, `&T`, `Option<T>`) applies at each
  instantiation it fits, as an inherited mode does, and is a no-op on the
  others, so
  `#[wasm_bindgen(slice = copy)] chunk: T` copies a `&[u8]` and passes an
  `ArrayBuffer` through unchanged.
  [#5445](https://github.com/wasm-bindgen/wasm-bindgen/pull/5445)

* Under `js_sys_unstable_apis`, the element APIs of `Array<T>`, `Map<K, V>`,
  `Set<T>`, `Iterator<T>`, `AsyncIterator<T>` and `Promise<T>` are
  `experimental_generic_mono` imports, so element types can be Rust types
  such as `String`, `bool` and `f64`, each crossing as itself. Writes take
  `&T`, so borrows still deref-coerce to the element type. `Array<T>`
  implements `From<Vec<T>>` and `From<&[T]>`, and `FromIterator` / `Extend`
  collect `T` or `&T` items into a typed `Array<T>`. Writes are bounded by
  `T: RefIntoWasmAbi` and reads by `FromWasmAbi`.
  [#5390](https://github.com/wasm-bindgen/wasm-bindgen/pull/5390)

* Under `js_sys_unstable_apis`, `Function` signatures, `ArrayTuple` elements
  and element callbacks also take Rust types: `Function<fn(String) -> u32>`
  calls, binds and converts closures with each argument crossing as itself,
  `ArrayTuple<(String, f64)>` gets and sets its elements, and the callbacks of
  the `Array` methods, `Promise::then` / `catch`, generators and `Map` / `Set`
  iteration receive and return Rust element types. `WeakMap` values can be
  Rust types, while its keys stay JS objects.
  [#5390](https://github.com/wasm-bindgen/wasm-bindgen/pull/5390)

* Added `aarch64-pc-windows-msvc` release artifacts.
  [#5439](https://github.com/wasm-bindgen/wasm-bindgen/pull/5439)

* `catch` on an import returning `js_sys::Promise<T>` rather than a `Result`
  returns a synchronous throw as a rejected promise, so the error surfaces at
  `.await` instead of unwinding through Wasm. The conversion goes through the
  new `wasm_bindgen::convert::FromCaughtException` trait, which js-sys
  implements for `Promise<T, E>`.
  [#5442](https://github.com/wasm-bindgen/wasm-bindgen/pull/5442)

* Added `SafeInteger<u64>` and `SafeInteger<i64>` (aliased `SafeU64` and
  `SafeI64`), which cross the boundary as a JS `number` instead of a
  `BigInt`, in every position including `catch`, `Option`, `Vec`, closures,
  `async` imports and `experimental_generic_mono` generics. The safe integer range is checked under debug assertions.
  [#5455](https://github.com/wasm-bindgen/wasm-bindgen/pull/5455)

* `panic=unwind` is now supported across the `wasm-bindgen` boundary on
  Emscripten, including legacy eh and `exnref` eh. Panics reaching an export or
  closure are thrown to JavaScript as `PanicError` with the shadow stack
  restored and `#[wasm_bindgen(catch)]` imports work. If a trap escapes an
  export, we call Emscripten's `abort()`; any other exception is rethrown to
  the caller unchanged. The catch wrappers are emitted for every Emscripten
  module containing exception-handling instructions, so existing
  `-Cpanic=abort` builds get them too: `#[wasm_bindgen(catch)]` imports are
  handled in wasm there, and traps now go through `abort()`.
  [#5457](https://github.com/wasm-bindgen/wasm-bindgen/pull/5457)

* Added the experimental `js_sys::BufferSourceLike` marker trait for
  TypeScript's `BufferSource` (`ArrayBuffer | ArrayBufferView`) as an
  `experimental_generic_mono` argument bound, implemented for `&[u8]`,
  `Vec<u8>`, `ArrayBuffer`, `DataView` and every typed array, owned and
  borrowed. Each crosses as itself, so the handles share one binding, and
  `Option<impl BufferSourceLike>` and `&[impl BufferSourceLike]` work under
  the same bound. `&[&[u8]]` and `&[Vec<u8>]` are now slice arguments, whose
  elements reach JS as `Uint8Array` copies.
  [#5444](https://github.com/wasm-bindgen/wasm-bindgen/pull/5444)

* Added an experimental `js_sys` marker trait per typed array, named
  `<TypedArray>Like` (`Uint8ArrayLike`, `Float32ArrayLike`, ...), as the
  `experimental_generic_mono` argument bound for a parameter declared as
  that one typed array. Each is implemented for the handle, owned and
  borrowed, and for the slice and `Vec` of the element type that crosses as
  that array (`&[u8]` and `Vec<u8>` for `Uint8ArrayLike`), and not for the
  `ArrayBuffer`, `DataView` or other typed arrays that `BufferSourceLike`
  also takes. `Uint8ClampedArrayLike` and `Float16ArrayLike` take the handle
  alone. `Option<impl Uint8ArrayLike>` works as it does under
  `BufferSourceLike`.
  [#5444](https://github.com/wasm-bindgen/wasm-bindgen/pull/5444)

* `js_sys::Iterator` and `js_sys::AsyncIterator` implement `PartialEq` and
  `Eq`, comparing by identity as `Generator` and the other js-sys types do,
  so an imported type that `extends` one can derive them.
  [#5538](https://github.com/wasm-bindgen/wasm-bindgen/pull/5538)

* `getter` and `setter` on an imported function that is neither a `method`
  nor a `static_method_of` read and assign a JS variable on every call: a
  global, a member of a `js_namespace` or an export of a `module`, as in
  `#[wasm_bindgen(getter)] fn count() -> u32;` and
  `#[wasm_bindgen(setter)] fn set_count(value: u32);`. Unlike a
  `thread_local_v2` static, which is read once and cached, the value can
  change between reads and can be written, and with `catch` what a read or an
  assignment throws is an `Err`. An assignment is strict mode code in every
  output target, so one of a global that isn't declared, or that can have no
  effect, throws. An export of a module is read as the module has it now in
  every output target. It cannot be assigned from outside the module, so a
  `setter` in a `module` without a `js_namespace` is a compile error, as is a
  global whose name is a reserved word or no identifier.

### Changed

* CLI MSRV bumped from 1.86 to 1.88, which `walrus` 0.29 requires.
  [#5495](https://github.com/wasm-bindgen/wasm-bindgen/pull/5495)

* `VectorIntoWasmAbi`, `VectorFromWasmAbi` and `WasmDescribeVector` are
  soft-deprecated and no longer read: a vector crosses by its element's
  `IntoWasmAbi` / `FromWasmAbi`. Existing impls still compile. A type that
  implemented them without `IntoWasmAbi` / `FromWasmAbi` no longer crosses in
  a `Vec`, and generic code bounded by them alone needs `T: IntoWasmAbi` /
  `T: FromWasmAbi` to pass a `Vec<T>`. `OptionIntoWasmAbi` and
  `OptionFromWasmAbi` are soft-deprecated in favour of `MaybeIntoWasmAbi` and
  `MaybeFromWasmAbi`. All five will be removed in the next major release.
  A `&&T` crosses as its `&T` does, so a hand-written `IntoWasmAbi` for a
  `&&T` whose `&T` also implements it now conflicts and can be removed.
  [#5471](https://github.com/wasm-bindgen/wasm-bindgen/pull/5471)

* A `Vec<String>` and a `Vec` of an exported Rust type reach the generated JS
  as each element's own ABI rather than as a list of JS handles. What JS
  passes and receives is unchanged, except that a wrong element in what a
  `catch` import returns is now that import's `Err` rather than an exception
  thrown from the export that called it, and that a call rejected for an
  argument of the wrong class now leaves its other arguments untouched.
  [#5471](https://github.com/wasm-bindgen/wasm-bindgen/pull/5471)

* **Breaking (experimental):** under `js_sys_unstable_apis`, `FromIterator`
  and `Extend` for `Array` keep the items' type rather than erasing any
  `AsRef<JsValue>` items into an `Array<JsValue>`: `Array::from_iter([obj])`
  is an `Array<Object>`, and collecting `JsString` or `&Object` items into an
  `Array<JsValue>` needs them converted to `JsValue` first. `Array::of1` to
  `Array::of5` are generic, taking all arguments as `&T` of one type and
  returning `Array<T>`, so mixed arguments need converting to a common type
  such as `JsValue`. `Promise::resolve` takes its value by value rather than
  by reference, though references still work as the value. `Array::flat_map`
  and `try_flat_map` callbacks return an `Array<U>` rather than a `Vec<U>`, as
  `flatMap()` flattens arrays only and a `Vec` of numbers crosses as a typed
  array.
  `Array::from_iter_typed` and `extend_typed` are deprecated under the cfg, as
  `collect()` and `extend()` give the typed array directly.
  [#5390](https://github.com/wasm-bindgen/wasm-bindgen/pull/5390)

* **Breaking (experimental):** under `js_sys_unstable_apis`,
  `Function::call0` to `call9`, `bind1` to `bind9` and
  `ArrayTuple::get0` to `get7` / `set0` to `set7` no longer have type
  parameter defaults. A generic callback return in a `Result`, as in
  `Promise::then`, `Array::try_map` and `Array::try_reduce`, needs
  `Result<R, JsError>: ReturnWasmAbi` stated by generic callers not bounding
  `R` by `JsGeneric`, which implies it. `Array::from_iterable_map`
  and `from_async_map` bound their input by `RefIntoWasmAbi` and its items by
  `FromWasmAbi`, and `Generator::next` and `return_` bound `T` by
  `RefIntoWasmAbi`.
  [#5390](https://github.com/wasm-bindgen/wasm-bindgen/pull/5390)

* `JsGeneric` now has `IntoWasmAbi`, `FromWasmAbi`, `RefIntoWasmAbi` and
  `OptionFromWasmAbi` as supertraits, and bounds its `IntoWasmAbi::Abi` to
  fit a `Result` return, so generic code bounded only by `T: JsGeneric` can
  call the `experimental_generic_mono` element APIs. This applies without
  `js_sys_unstable_apis`. As `IntoWasmAbi`, `FromWasmAbi` and
  `RefIntoWasmAbi` each declare an `Abi` type, `T::Abi` under a `JsGeneric`
  bound is now ambiguous and needs writing as `<T as IntoWasmAbi>::Abi`.
  `Promising` is now implemented for `&T` where `T: Promising`, and for
  `String`, `str` and every number type, so a downstream `Promising` impl for a
  reference to its own type now conflicts.
  [#5390](https://github.com/wasm-bindgen/wasm-bindgen/pull/5390)

* Stabilized the `js_sys::Temporal` bindings and `Date::to_temporal_instant`,
  previously behind `js_sys_unstable_apis`, now that Temporal is Stage 4 and
  ships unflagged in Firefox 139, Chrome 144 and Node 26. They stay behind the
  `temporal` feature.
  [#5417](https://github.com/wasm-bindgen/wasm-bindgen/pull/5417)

* **Breaking (experimental):** under `js_sys_unstable_apis`, small built-in
  string results return `String` rather than `JsString`: `Error::message`,
  `name` and `to_string`, `Date::to_iso_string`, `to_string`,
  `to_date_string`, `to_time_string` and `to_utc_string`,
  `Number::to_fixed`, `to_precision`, `to_exponential` and
  `to_string_with_radix`, `RegExp::source`, `flags` and `to_string`,
  `Function::name`, `Symbol::to_string`, the `format` methods of
  `Intl.DateTimeFormat`, `NumberFormat`, `ListFormat`, `RelativeTimeFormat`
  and `DurationFormat`, the `format_range` methods of `Intl.DateTimeFormat`
  and `NumberFormat`, and the string fields of the `Intl` resolved options
  and format parts. `Date::to_json` returns `Option<String>`, `None` for an
  invalid date. `JSON::stringify` and `JSON::stringify_with_replacer` return
  `Result<Option<String>, JsValue>`, `None` for a value with no JSON form
  such as `undefined`, and the replacer receives the key as a `String`.
  [#5446](https://github.com/wasm-bindgen/wasm-bindgen/pull/5446)

* **Breaking (experimental):** under `js_sys_unstable_apis`, `From<JsValue>`
  for `Error` and its subclasses (`TypeError`, `RangeError`,
  `WebAssembly::RuntimeError`, …) is no longer an unchecked cast. A caught
  exception or a promise rejection can be any JS value, so a value without a
  string `message` and `name` is wrapped in a new error of that type, with
  the value as its `cause`. `unchecked_into` remains the unchecked cast.
  [#5446](https://github.com/wasm-bindgen/wasm-bindgen/pull/5446)

* The experimental `#[wasm_bindgen(experimental_tokio)]` support targets the
  hosted event loop of the current Tokio patchset (`1.54.1-cf.emscripten`),
  which ticks itself from host callbacks and needs Emscripten 6.0.12 or
  later. The mio patch is no longer needed. A `jspi, experimental_tokio`
  export no longer admits a second invocation while one is parked, and
  `--cfg tokio_unstable_jspi_hooks` is gone.
  [#5466](https://github.com/wasm-bindgen/wasm-bindgen/pull/5466)

* **Breaking (experimental):** `wasm_bindgen_futures::tokio` is reduced to one
  type, `EventLoop`, a hosted event loop held by every root and task on it.
  `schedule` becomes `EventLoop::current().schedule`, `schedule_isolated`
  becomes `EventLoop::new().schedule`, `try_set_ambient` becomes
  `EventLoop::from_local(rt).set_ambient()`, and `with_ambient` is removed
  (`EventLoop::ambient()` returns the ambient loop). `EventLoop::spawn` keeps
  an isolated loop alive past its root, for work such as a `ctx.waitUntil`,
  and `EventLoop::enter` roots the `experimental_tokio` exports it calls on a
  host-owned loop, such as one per Durable Object instance.
  [#5467](https://github.com/wasm-bindgen/wasm-bindgen/pull/5467)

* Awaiting a `js_sys::Promise<T, E>` converts the rejection reason through
  `E: From<JsValue>` rather than `E: FromWasmAbi`, as a `catch` import's
  error does, since JS can reject with any value. JS types still convert
  unchecked, a Rust error type can inspect the reason, and a value type such
  as `String` is no longer accepted as `E` there.
  [#5442](https://github.com/wasm-bindgen/wasm-bindgen/pull/5442)

* An `async` export resolves its promise with the value converted through
  `IntoWasmAbi`, exactly as a sync return of the same type, rather than
  through `Into<JsValue>`, so any returnable type such as `char` can be
  returned from an `async` export. The rejection still converts through
  `Into<JsValue>`, as a sync `Result` error does. A resolved type that only
  implements `From<T> for JsValue` no longer compiles; return
  `JsValue::from(value)` instead. Casts between externref types, and from
  `()` to an externref, no longer call into JS.
  [#5453](https://github.com/wasm-bindgen/wasm-bindgen/pull/5453)

* `JsOption<T>` reads `null` as empty, as `Option<T>` does, in `is_empty`,
  `as_option`, `into_option` and the `unwrap` family, so a JS `null` in a
  `JsGeneric` position is `None` rather than a `T`. The empty value produced
  from Rust is still `undefined`.
  [#5463](https://github.com/wasm-bindgen/wasm-bindgen/pull/5463)

* **Breaking:** `T | null | undefined` is now `Nullable<Option<T>>` rather than
  `Option<Nullable<T>>`, which no longer crosses the boundary. The outer
  `Nullable` claims `null` and the `Option` inside reads the rest, so
  `Option<T>` reads `null` and `undefined` as `None` wherever it appears
  instead of only `undefined` when wrapping a `Nullable`. `null` is
  `Nullable::Null`, `undefined` is `Nullable::Value(None)`, and the generated
  JS and TypeScript are unchanged. `JsNullable<T>` converts from and into
  `Nullable<Option<T>>`, `Option<T>` upcasts to it, and
  `TryFromJsValue::NULLABLE` is removed. `Option<Nullable<T>>` still compiles
  in `JsValue` conversions and as a generic argument such as an `Array`
  element, where `null` now reads as `None` instead of `Some(Nullable::Null)`,
  so those uses need updating by hand.
  [#5468](https://github.com/wasm-bindgen/wasm-bindgen/pull/5468)

* `getter` and `setter` on an imported function that is neither a `method`
  nor a `static_method_of` were accepted and ignored, which bound a call of
  the function's name. They now read and assign the variable that they name,
  so an import that meant the call has to drop the attribute. On a
  `constructor` they are still ignored, now with a warning.

### Fixed

* With `--debug`, the `module` target no longer exports the instance's exports
  as `__wasm`: Cloudflare Workers takes each export of a bundle's entry module
  for a handler and failed to start on that one.

* Updated `walrus` to 0.29.1. The DWARF that `--keep-debug` and
  `--split-debug-info` write now has location lists and local indices that
  match the emitted code, and an `if` with an empty `else` is written without
  the `else`. A `DW_AT_high_pc` in code the linker removed keeps its
  fixed-width form, so `wasm-opt -g` no longer aborts with "compile unit size
  was incorrect" when it updates that DWARF.
  [#5495](https://github.com/wasm-bindgen/wasm-bindgen/pull/5495)

* With `panic=unwind`, an exception thrown by a JS import without `catch`
  now drops the locals of the Rust frames it unwinds through. Imported
  functions and statics, the conversion of a `JsValue` to an exported class,
  and the calls into JS of `experimental_generic_mono` imports and of
  internal conversions such as `JsValue::from` for strings are now
  `extern "C-unwind"` with `panic=unwind`; with `panic=abort` these imports
  stay `extern "C"`. A `"C"` call is treated as unable to unwind, so imported
  functions and `experimental_generic_mono` imports skipped that cleanup in
  optimized builds, and since rust-lang/rust#166841 (nightlies from
  2026-12-12) imported functions did in unoptimized builds too.
  [#5529](https://github.com/wasm-bindgen/wasm-bindgen/pull/5529)

* Dropping a pending `JsFuture` now releases the waker it was last polled
  with. The promise's callbacks keep the future's state alive until the
  promise settles, so a promise that never settles used to keep that waker,
  and the task and runtime behind it, alive forever.
  [#5509](https://github.com/wasm-bindgen/wasm-bindgen/pull/5509)

* Dropping a pending `JsFuture` now hands its promise callbacks to the JS GC,
  so they and the future's state are freed with a promise that never settles
  instead of being kept forever. `Closure::into_js_value` no longer requires
  `T: WasmClosure`, as nothing in it does.
  [#5510](https://github.com/wasm-bindgen/wasm-bindgen/pull/5510)

* A `catch` import declared as an `async fn` now returns a synchronous throw
  from the JS function as `Err`, like a rejection, instead of failing on the
  missing promise.
  [#5506](https://github.com/wasm-bindgen/wasm-bindgen/pull/5506)

* The browser test runner serves `.mjs` assets with a `text/javascript`
  `Content-Type`, so module scripts imported by browser tests are accepted
  under the browser's strict MIME type checking.
  [#5499](https://github.com/wasm-bindgen/wasm-bindgen/issues/5499)

* On Emscripten with `-Cpanic=abort`, a JavaScript exception thrown by an
  import without `#[wasm_bindgen(catch)]` now aborts instead of propagating
  through Rust frames that can't unwind: it is passed to Emscripten's
  `abort()`, so `Module.onAbort` receives the original error, a `set_on_abort`
  handler fires and the caller gets a `RuntimeError`. Emscripten's own
  `ExitStatus` and `'unwind'` exceptions still propagate, and `panic=unwind`
  builds are unchanged.
  [#5494](https://github.com/wasm-bindgen/wasm-bindgen/pull/5494)

* Value async iterables in WebIDL (`async iterable<V>`) now only generate a
  `values()` method, matching the WebIDL spec. Previously, they also generated
  `entries()` and `keys()` methods, which do not exist at runtime
  (e.g. `ReadableStream::entries()` and `ReadableStream::keys()` in web-sys).
  Optional arguments of async iterable declarations are now also supported,
  adding e.g. `ReadableStream::values_with_options()`.
  [#5458](https://github.com/wasm-bindgen/wasm-bindgen/pull/5458)

* The `entries()`, `keys()` and `values()` methods of WebIDL iterable, maplike
  and setlike declarations are no longer skipped when their key or value type
  is defined later. This adds the missing `XrHand::entries()` and
  `XrHand::values()` in web-sys.
  [#5458](https://github.com/wasm-bindgen/wasm-bindgen/pull/5458)

* The `entries()` method of WebIDL value iterables (`iterable<V>`) now returns
  an iterator over `[index, value]` pairs, matching the WebIDL spec, instead of
  an iterator over values. This changes the typed return type of e.g.
  `XrInputSourceArray::entries()` in web-sys.
  [#5458](https://github.com/wasm-bindgen/wasm-bindgen/pull/5458)

* Async exports taking `&mut self` or a `&mut T` argument now compile with
  `panic=unwind`. The future returned to `future_to_promise` held the borrow
  across an `.await`, which is never `UnwindSafe`. The receiver and arguments
  are still required to be `RefUnwindSafe` / `UnwindSafe`, as for sync exports.
  The future of an async export is no longer required to be `UnwindSafe` as a
  whole, so values it holds across an `.await` are not checked, like the locals
  of a sync export.
  [#5474](https://github.com/wasm-bindgen/wasm-bindgen/pull/5474)

* Under `js_sys_unstable_apis`, iterating an `Array` by value no longer stops
  at the first `undefined` element.
  [#5390](https://github.com/wasm-bindgen/wasm-bindgen/pull/5390)

* `Generator::next_iterator` calls the generator's `next` method rather than a
  nonexistent `next_iterator`.
  [#5390](https://github.com/wasm-bindgen/wasm-bindgen/pull/5390)

### Removed

* Removed `convert::VectorRefIntoWasmAbi`. A `&[T]` crosses for every
  `T: RefIntoWasmAbi`, which is the bound to declare on an
  `experimental_generic_mono` import in its place.
  [#5471](https://github.com/wasm-bindgen/wasm-bindgen/pull/5471)

## [0.2.130](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.129...0.2.130)

### Added

* `extends` takes a parent with type arguments, concrete or naming the
  child's own parameters: `#[wasm_bindgen(extends = Map<JsString, Number>)]`
  or `type Scores<T>` with `extends = Map<JsString, T>`. The generated
  conversions go through `JsCast`, since a parent's `From<JsValue>` only
  exists at its default type arguments.
  [#5441](https://github.com/wasm-bindgen/wasm-bindgen/pull/5441)

* A borrowed number, `bool`, `char` or borrowed string crosses by copy, so
  `&f64`, `&Option<T>`, `&Nullable<T>`, `Option<&f64>` and
  `Option<&Nullable<T>>` are argument types, and an
  `experimental_generic_mono` import taking `&T` accepts `T = f64`,
  `Option<f64>` or `Nullable<String>`, as std's `contains(&T)` does.
  [#5436](https://github.com/wasm-bindgen/wasm-bindgen/pull/5436)

* Added a rejection type parameter to `js_sys::Promise<T, E = JsValue>`,
  mirrored on `JsFuture<T, E>`, `PromiseState<T, E>` and
  `PromiseWithResolvers<T, E>`. Awaiting a `Promise<T, E>` yields
  `Result<T, E>`, converting the rejection reason as an `E` the same unchecked
  way the fulfilled value is converted as a `T`. Both parameters are covariant
  under `Upcast`; `catch`, `then_with_reject` and the `withResolvers` reject
  function receive an `E`; `all_tuple` / `all_settled_tuple` carry a shared `E`
  through; and under `js_sys_unstable_apis`, `Promise::new`, `Promise::reject`
  and `Promise::any` are typed on the rejection too, `any` as
  `AggregateError`. The default keeps existing `Promise<T>` code unchanged.
  `PromiseWithResolvers<T, E>` is invariant in both, since its `resolve` and
  `reject` functions take them, and `JsFuture<T, E>` is `UnwindSafe` whenever
  `T` and `E` are.
  [#5426](https://github.com/wasm-bindgen/wasm-bindgen/pull/5426)

* Added the `--js-string-builtins` CLI flag, importing `static_string`
  constants as [JS String Builtins](https://github.com/WebAssembly/js-string-builtins)
  string constants from `wasm:js/string-constants` instead of defining them in
  the JS glue. With reference types, `static_string` constants now occupy
  fixed `externref` table slots filled in when the module is instantiated, so
  cloning and dropping them is free and never calls into JS.
  [#5401](https://github.com/wasm-bindgen/wasm-bindgen/pull/5401)

* Added `Nullable<T>`, re-exported as `js_sys::Nullable`, for a `T | null`
  value at the JS boundary, as `Option<T>` is for `T | undefined`, with
  `Option<Nullable<T>>` for `T | null | undefined`. Both are accepted wherever
  `Option<T>` is, for every `T` and in every position: JS `null` is
  `Nullable::Null` and is sent back as `null`, while `undefined` into a plain
  `Nullable<T>` goes to `T`'s own conversion. A plain `Option<T>` still reads
  both `undefined` and `null` as `None` and writes `None` as `undefined`; the
  `Option` layer of `Option<Nullable<T>>` treats only `undefined` as `None`,
  since `null` has to reach the `Nullable` layer. `Option<T>` converts from
  and into `Nullable<T>`, and
  `JsNullable<T>` converts from both and into `Option<Nullable<T>>` for
  `T: JsGeneric`.
  The API follows `Option`'s, including `ok_or`, `and_then`, `filter`,
  `as_deref`, `take`, `replace` and `IntoIterator`, and
  `--cfg wasm_bindgen_unstable_try_trait` enables `?` on nightly.
  `NullableIntoWasmAbi` / `NullableFromWasmAbi` carry `Nullable<T>`'s `null`
  for every `T`, and are supertraits of `JsStringLike` and the js-sys
  primitive-union markers, so `Nullable<impl JsStringLike>` and
  `Nullable<impl JsNumberOrStringLike>` work under `experimental_generic_mono`,
  and `Nullable<T>` erases like `Option<T>` on a generic import.
  [#5410](https://github.com/wasm-bindgen/wasm-bindgen/pull/5410)
  [#5423](https://github.com/wasm-bindgen/wasm-bindgen/pull/5423)

* `Nullable<T>` converts into `JsValue` with `From`, `Null` becoming `null`
  as `None` becomes `undefined` for `Option<T>`, and `Option<T>`,
  `Nullable<T>` and `Result<T, E>` are `Promising` for any `T: Promising`,
  so a `Promise<Nullable<JsString>>` awaits to a `Nullable<JsString>`.
  `String` and `&str` upcast to `JsValue`, and `String` to itself, so a
  `Promise<String>` from an `experimental_generic_mono` import is `JsGeneric`
  and upcasts to `Promise<JsValue>` as `Promise<bool>` does. Together these
  make a `Promise<Nullable<JsString>>` or `Promise<String>` from a mono
  import usable wherever a promise is expected. `&str` and `String` upcast to
  each other, so an `Array<&str>` inferred from borrowed arguments settles to
  `Array<String>`. `Option<T>` and `Nullable<T>` upcast to `JsValue` whenever
  `T` does, so a `Promise<Option<String>>` relabels to `Promise<JsValue>`, and
  `Undefined` and `Null` upcast to `Option<T>` and `Null` to `Nullable<T>`, so a
  `Function<fn(A) -> R>` stands in for a `Function<fn(A, Option<B>) -> R>`.
  Every Rust and JS carrier wraps into `Option<Target>` and `Nullable<Target>`
  whenever it upcasts to `Target`, and `Nullable<T>` upcasts to `Option<T>`,
  so an `Array<JsString>` relabels to `Array<Option<JsString>>` or
  `Array<Option<Nullable<JsString>>>`, and a `Function<fn(Option<T>) -> R>`
  stands in for a `Function<fn(T) -> R>`.
  [#5427](https://github.com/wasm-bindgen/wasm-bindgen/pull/5427)
  [#5437](https://github.com/wasm-bindgen/wasm-bindgen/pull/5437)

* Added `MaybeIntoWasmAbi` / `MaybeFromWasmAbi`, the ABI of `Option<T>` for
  every `T`, with an associated `MaybeAbi` that lets a type without a spare
  value in its own ABI, such as `i32` or `f64`, pick a wider one. `Option<T>`
  converts through it, and a blanket impl provides it for every
  `OptionIntoWasmAbi` / `OptionFromWasmAbi` type, so existing impls and bounds
  are unaffected. `NullableIntoWasmAbi` / `NullableFromWasmAbi` extend it with
  `null`. As a result, `Option<impl JsNumberOrStringLike>` and the other
  primitive-union bounds now work in `experimental_generic_mono` imports
  without a `where Option<T>: IntoWasmAbi` clause.
  [#5423](https://github.com/wasm-bindgen/wasm-bindgen/pull/5423)

* Under `js_sys_unstable_apis`, `RegExp::exec` and `JsString::match_` return
  `Nullable<T>` rather than `Option<T>`, as the JS APIs return `null` on no
  match.
  [#5410](https://github.com/wasm-bindgen/wasm-bindgen/pull/5410)

* Added the `slice = view | copy | array` and `vec = copy | array`
  attributes for imported JS functions, choosing what JS receives for a
  sequence argument with numeric elements: a live typed array over wasm
  memory, a fresh typed array, or a fresh plain `Array`. `slice` applies to
  borrowed slices (`&[T]`, `Option<&[T]>`, `Clamped<&[u8]>`) and `vec` to
  owned ones (`Vec<T>`, `Box<[T]>`, `Option<Vec<T>>`, `Clamped<Vec<u8>>`).
  Each key is accepted per argument, per function and per `extern "C"` block,
  with a more specific level overriding a broader one. Inherited from a
  function or block, a key only affects arguments of its own shape; written
  on an argument it doesn't fit, it is an error. A generic element type
  resolves the mode per instantiation under `experimental_generic_mono`,
  where `Option<&[T]>` is now supported too. Neither key is accepted on
  exported functions.
  [#5384](https://github.com/wasm-bindgen/wasm-bindgen/pull/5384)

* Borrowed slices of `String`, `&str`, `bool`, `char` and exported enums
  (`&[T]` and `Option<&[T]>`) can be passed to imported JS functions,
  arriving as a fresh `Array`.
  [#5384](https://github.com/wasm-bindgen/wasm-bindgen/pull/5384)

* Slices of every `JsStringLike` shape, including `&String`, `&Box<str>`,
  `&Cow<str>` and `&JsString`, can be passed to imported JS functions, and
  `JsStringLike` alone bounds a `&[T]` argument of an
  `experimental_generic_mono` import.
  [#5384](https://github.com/wasm-bindgen/wasm-bindgen/pull/5384)

* Owned vectors (`Vec<T>`, `Box<[T]>`, `Option<Vec<T>>`) of `bool`, `char`
  and string enums can be passed to and from JS, and `Vec<&str>` can be
  passed to JS.
  [#5384](https://github.com/wasm-bindgen/wasm-bindgen/pull/5384)

* String enums implement `TryFromJsValue`, accepting only their listed values,
  so they can be used as dynamic-union variant payloads.
  [#5376](https://github.com/wasm-bindgen/wasm-bindgen/pull/5376)

* Added `#[wasm_bindgen(reinit = "reconstruct")]` for exported structs. After
  the module is reinitialized, a stale JS wrapper of such a class re-runs its
  constructor with the originally passed arguments on next use instead of
  throwing. The generated export glue now runs the termination/reinit guard
  before converting arguments, so a pending reinit takes effect before any
  linear memory is touched.
  [#5375](https://github.com/wasm-bindgen/wasm-bindgen/pull/5375)

* Added `JsValue::from_utf8_lossy` to create a JS string directly from a
  `&[u8]`, decoding on the JS side with replacement characters for invalid
  UTF-8 instead of requiring a `String::from_utf8_lossy` allocation first.
  [#5370](https://github.com/wasm-bindgen/wasm-bindgen/pull/5370)

* Documented in the guide that passing an exported Rust type by value moves it
  out of the JavaScript object, which throws on any later use.
  [#5354](https://github.com/wasm-bindgen/wasm-bindgen/pull/5354)

* Added Rolldown compatibility to the deployment docs in the guide.
  [#5355](https://github.com/wasm-bindgen/wasm-bindgen/pull/5355)

* Added `source` property to ToggleEvent.
  [#5353](https://github.com/wasm-bindgen/wasm-bindgen/pull/5353)

* Added 11 experimental `js-sys` marker traits for every union of two or more
  of the TypeScript `bigint`, `boolean`, `number`, and `string` primitive
  categories. Traits such as `JsNumberOrStringLike` can bound
  `experimental_generic_mono` import parameters while preserving each concrete
  Rust type's native ABI representation. String-containing unions accept every
  `wasm_bindgen::JsStringLike` type.
  [#5341](https://github.com/wasm-bindgen/wasm-bindgen/pull/5341)

* Added the experimental `js_sys::PropertyKey` marker trait for the
  `string | number | symbol` keys accepted by TypeScript's `Record` type.
  `JsNumberOrStringLike` widens to `PropertyKey`.
  [#5341](https://github.com/wasm-bindgen/wasm-bindgen/pull/5341)

* `JsStringLike` and the `js-sys` string primitive-union traits now accept
  `&String`, `&Box<str>` and `&Cow<str>`. These shapes, and `Option` of each,
  also work as plain import argument types.
  [#5374](https://github.com/wasm-bindgen/wasm-bindgen/pull/5374)

* Added support for threads on memory64 (`wasm64-unknown-unknown` with
  `+atomics`). On memory64, `__wbindgen_thread_destroy` takes JS numbers.
  [#5378](https://github.com/wasm-bindgen/wasm-bindgen/pull/5378)

* Added `js-sys` bindings for the modern ECMAScript builtins that were still
  missing: the `Iterator` helpers (`Iterator.from` as `from_iterable`,
  `Iterator.concat`, `map`,
  `filter`, `take`, `drop`, `flatMap`, `reduce`, `toArray`, `forEach`, `some`,
  `every`, `find`), `Map` / `WeakMap` `getOrInsert` and `getOrInsertComputed`,
  `Object.groupBy` and `Map.groupBy`, `Promise.try` and
  `Promise.withResolvers` (with a `PromiseWithResolvers<T>` type), explicit
  resource management (`DisposableStack`, `AsyncDisposableStack`,
  `SuppressedError`, `Symbol.dispose`, `Symbol.asyncDispose`), `Uint8Array`
  base64 and hex conversion (`fromBase64`, `fromHex`, `toBase64`, `toHex`,
  `setFromBase64`, `setFromHex`, with `Base64Options`, its `Base64Alphabet`
  and `Base64LastChunkHandling` enums and a `SetFromResult` type), `Error.isError`, `Math.sumPrecise`, `Math.f16round`,
  `RegExp.escape` and the `dotAll`, `hasIndices` and `unicodeSets` flag
  getters, `String.prototype.isWellFormed` and `toWellFormed`,
  `Symbol.prototype.description`, `JSON.rawJSON` and `JSON.isRawJSON`, and
  the typed array `toReversed`, `toSorted`, `with`, `findLast`,
  `findLastIndex`, `includes` and `indexOf` methods. From ECMA-402, the
  `Intl.Locale` `firstDayOfWeek` and `variants` getters. From the WebAssembly
  JS API, `WebAssembly.JSTag`, the compile-options variants of `validate`,
  `compile`, `compileStreaming`, `instantiate`, `instantiateStreaming` and
  the `Module` constructor (taking a `CompileOptions` dictionary, with an
  `InstantiatedSource` result type),
  `Memory` `toResizableBuffer` and `toFixedLengthBuffer`, `Global.valueOf`
  and `Exception.stack`.
  [#5403](https://github.com/wasm-bindgen/wasm-bindgen/pull/5403)
  [#5421](https://github.com/wasm-bindgen/wasm-bindgen/pull/5421)

### Changed

* Reworked the `js_sys::Temporal` bindings and `Date::to_temporal_instant`,
  which stay behind `js_sys_unstable_apis` and now also need the new `temporal`
  feature, against the final Stage 4
  specification and reshaped them to the web-sys conventions. Inputs are
  typed: `*Like` dictionaries such as `PlainDateLike` for `from`, calendar-free
  `*Fields` dictionaries for `with`, and the bare form of a method takes the
  type its argument converts to (`&str` time zones and calendars, `&PlainTime`,
  `&Duration`, `&Self` for `until`/`since`/`equals`), while every other member
  of a specification union gets a `_with_<type>` variant, so
  `with_calendar_with_plain_date`, `add_with_duration_like`, `add_with_str`,
  `equals_with_zoned_date_time`, `with_plain_time_with_str`,
  `PlainYearMonth::from_with_plain_date` and the typed `relativeTo`, `calendar`,
  `timeZone` and `plainTime` dictionary setters all exist; `compare` keeps
  taking `&Self` only. Optional arguments expand to the plain method plus
  `_with_options`/`_and_options`, `to_locale_string` takes no locale, a
  `_with_str`/`_with_str_sequence` one or an `Option<&str>` with options, and `round`,
  `total` and `get_time_zone_transition` take their options dictionary, with
  `round_with_unit`, `total_with_unit` and
  `get_time_zone_transition_with_direction` shortcuts. The option dictionaries
  are `OverflowOptions`, `DifferenceOptions`, `RoundToOptions::new(unit)`,
  `DurationTotalOptions::new(unit)`, `TimeZoneTransitionOptions::new(direction)`
  and friends, the enums drop their `Temporal` prefix (`Overflow`, `Unit`,
  `LargestUnit`, `TransitionDirection`, …). Bindings for the removed
  `toPlainYearMonth`/`toPlainMonthDay` on `PlainDateTime` and `ZonedDateTime`,
  `ZonedDateTime::with_plain_date` and `PlainTime::to_plain_date_time` are gone,
  `offset_nanoseconds` returns `f64`, `era`, `era_year`, `week_of_year` and
  `year_of_week` return `Option`s, `fractionalSecondDigits` is a `u8`,
  `get_time_zone_transition` returns `Nullable<ZonedDateTime>`,
  `to_js_string_with_options` and `to_locale_string` are fallible, constructors
  expand their optional trailing fields (`PlainTime::new()`, `new_with_hour`, …,
  `PlainDate::new_with_calendar`), and `catch` follows the specification:
  `equals`, `compare`, the typed `from` forms (except `PlainYearMonth`'s date
  conversions, which can leave the range) and the option-less
  `Instant`/`PlainTime` arithmetic are infallible, while
  `ZonedDateTime::start_of_day`, `hours_in_day` and
  `PlainDate::to_plain_year_month` are fallible. Fallible bindings return
  `Result<T, RangeError>`, or `Result<T, Error>` where a property bag, a
  `relativeTo`/`plainTime` union or `Intl` options can also throw a `TypeError`. `PartialEq`/`Eq` on the
  date-time types compare by the spec `equals()`, and `Instant` and `PlainTime`
  are `Ord` through `compare()`.
  [#5402](https://github.com/wasm-bindgen/wasm-bindgen/pull/5402)

* The js-sys `JsFunction*` traits' associated types (`Ret`, `ArgN`, `BindN`)
  no longer carry a `JsGeneric` bound, so a `Function<fn(..)>` signature may
  name a converted carrier such as `Nullable<JsString>`, and
  `Function::from_closure` accepts a closure with converted arguments. Generic
  code over these traits that calls `call*` or `bind*` now needs the bound
  itself, as `where F::Ret: JsGeneric, F::Arg1: JsGeneric`. The hidden
  `PromiseTuple` trait's `Joined` and `Settled` likewise drop it, its
  Rust-tuple impl packing the promise handles directly rather than upcasting
  each, and the
  `JsGeneric` bounds that only existed to satisfy a `Function<fn(..)>` slot
  or to tag a type argument are gone: `Promising for Promise<T, E>`,
  `Promise::new_typed`, the `PromiseWithResolvers` `resolve`/`reject`
  getters, the `PropertyDescriptor` `get`/`set` accessors, `WeakMap::new` and
  the `entries`/`from_entries` family of `Array`, `Set`, `Map` and `Object`.
  [#5427](https://github.com/wasm-bindgen/wasm-bindgen/pull/5427)

* `Option<T>: TryFromJsValue` now reads `null` as `None`, as the `Option<T>`
  ABI does, so `Option::<JsValue>::try_from_js_value(JsValue::NULL)` is
  `None` where it was `Some(null)`. A `T` that accepts `null` as a distinct
  value space sets the new `TryFromJsValue::NULLABLE` const, as
  `Nullable<T>` does, and an `Option` of it passes `null` through, so
  `Option<Nullable<T>>` reads it as `Some(Nullable::Null)`. `Nullable<T>`
  itself converts from a `JsValue` with `TryFromJsValue`.
  [#5427](https://github.com/wasm-bindgen/wasm-bindgen/pull/5427)

* With reference types, `static_string` constants and the reserved
  `undefined`, `null`, `true` and `false` values are stored at fixed slots of
  the `externref` table, which is now sized to include them, and cloning or
  dropping them no longer allocates or calls into JS. The per-string JS import
  function is no longer emitted.
  [#5401](https://github.com/wasm-bindgen/wasm-bindgen/pull/5401)

* **Breaking (experimental):** `experimental_generic_mono` imports no longer add
  hidden ABI bounds to the generated wrapper. The conversion bounds each
  position needs are now declared on the import like any other bound:
  `T: IntoWasmAbi` for an argument, `T: RefIntoWasmAbi` (a new trait in
  `wasm_bindgen::convert`) for a `&T` argument, `T: VectorRefIntoWasmAbi` for a
  `&[T]` or `Option<&[T]>` argument, `T: FromWasmAbi` for a return
  (`+ 'static` when `async`), `A: FromWasmAbi` for a callback argument and
  `R: IntoWasmAbi` for a callback return. A missing bound is reported at the
  position that needs it.
  [#5385](https://github.com/wasm-bindgen/wasm-bindgen/pull/5385)

* The generated `TextDecoder` no longer sets `fatal: true`. Rust `&str` is
  always valid UTF-8, so this only removes a redundant check and lets
  `JsValue::from_str` and `JsValue::from_utf8_lossy` share a single decoder.
  [#5370](https://github.com/wasm-bindgen/wasm-bindgen/pull/5370)

* Replaced the `once_cell` dependency with `core::cell::LazyCell`, which is
  available now that the library MSRV is 1.81.
  [#5359](https://github.com/wasm-bindgen/wasm-bindgen/pull/5359)

* Under `js_sys_unstable_apis`, the unsuffixed `Object::define_property`,
  `Object::from_entries`, `Object::get_own_property_descriptor`,
  `Object::has_own`, `Object::property_is_enumerable`,
  `Reflect::define_property`, `Reflect::delete_property`, `Reflect::get`,
  `Reflect::get_own_property_descriptor`, `Reflect::has`, and `Reflect::set`
  now take a generic `K: PropertyKey` key, accepting string, number, or symbol
  keys. `Object::get_own_property_descriptor` and
  `Reflect::get_own_property_descriptor` now return
  `Option<PropertyDescriptor<T>>`, and `Reflect::has` now takes an
  `&Object<T>` target. Callers passing `&"key".into()` should pass `"key"` (or
  another concrete key type) instead.
  [#5341](https://github.com/wasm-bindgen/wasm-bindgen/pull/5341)

* `wasm-bindgen-test` no longer depends on `async-trait`. Its benchmark code
  now uses native `async fn` in traits.
  [#5365](https://github.com/wasm-bindgen/wasm-bindgen/pull/5365)

* Escape string inputs in `debugString`.
  [#5366](https://github.com/wasm-bindgen/wasm-bindgen/pull/5366)

* `#[wasm_bindgen]` now warns when a function sets more than one of `this`,
  `getter`, `setter`, `indexing_getter`, `indexing_setter` and
  `indexing_deleter`. Only one of them takes effect, and the others used to be
  ignored silently. Conflicting options will be an error in the next major
  version.
  [#4272](https://github.com/wasm-bindgen/wasm-bindgen/issues/4272)
  [#5369](https://github.com/wasm-bindgen/wasm-bindgen/pull/5369)

* `&[T]`, `Vec<T>`, `Box<[T]>`, `Option<Vec<T>>` and `Option<Box<[T]>>`
  arguments with a number element type are now declared in TypeScript and
  JSDoc as the typed array or a plain array (e.g. `Uint8Array | number[]`, or
  `BigInt64Array | bigint[]` for 64-bit elements), matching what the generated
  JS already accepts. Read-write struct fields of these types are declared as
  a getter and setter pair. `&mut [T]` arguments still take only a typed
  array, since the results are copied back into its buffer, and so do
  `Clamped` arguments, since numbers in a plain array would wrap around
  instead of being clamped.
  [#4504](https://github.com/wasm-bindgen/wasm-bindgen/issues/4504)

* Numeric enums are passed between JS and Rust as an `f64`, so a value from
  JS that isn't one of the enum's values, such as `'abc'`, `NaN`, `1.5` or
  `2 ** 32`, throws "invalid enum value passed" in release builds too,
  rather than becoming variant 0 or being truncated. Conversions from
  `JsValue` likewise reject `NaN` and fractions. Values above
  `i32::MAX` in a `#[repr(u32)]` enum are now returned to JS unchanged
  rather than as negative numbers.
  [#5384](https://github.com/wasm-bindgen/wasm-bindgen/pull/5384)

* A `Vec<T>` of a numeric enum passed from JS checks each element as a
  single enum value, so a wrong element throws the same error a single
  argument would, rather than "array contains a value of the wrong type".
  [#5384](https://github.com/wasm-bindgen/wasm-bindgen/pull/5384)

### Fixed

* `Upcast::upcast` and `upcast_into` no longer let a safe `UpcastFrom` impl
  extend a borrow's lifetime: `ErasableGeneric::Repr` now keeps the real
  lifetime of a reference, slice, `&str`, closure reference or
  `ScopedClosure` instead of `'static`, so the `Repr`-equality bound rejects
  such an upcast. A generic import likewise no longer accepts an owned
  `ScopedClosure` that borrows a non-`'static` value, which handed JS a
  closure over freed data; borrowed arguments, and owned ones that only
  contain a borrow, still accept any lifetime.
  [#5178](https://github.com/wasm-bindgen/wasm-bindgen/pull/5178)

* Concurrent calls to the `web` and `no-modules` init function no longer
  instantiate the module more than once; later calls share the in-flight
  initialization and resolve to the same instance.
  [#5429](https://github.com/wasm-bindgen/wasm-bindgen/pull/5429)

* `js_sys::Promise::catch_map`'s handler now receives the rejection reason,
  typed as the promise's `E`, instead of the reason mislabelled as the
  fulfilled type `T`. A handler on a `Promise<Foo>` written as `|v: Foo|` must
  take `JsValue`; it was never a `Foo`.
  [#5426](https://github.com/wasm-bindgen/wasm-bindgen/pull/5426)

* Large JS snippets (`module = "..."`, `inline_js`) and
  `typescript_custom_section` expressions such as `include_str!` no longer make
  compilation slow or print "constant evaluation is taking a long time"
  warnings. The macro now lays out the `__wasm_bindgen_unstable` custom section
  as a `#[repr(C)]` struct of byte arrays, so const evaluation copies each
  chunk at once instead of byte by byte. A crate with a 5 MB snippet went from
  64 s to under a second for `cargo check`; the section's bytes are unchanged.
  [#5413](https://github.com/wasm-bindgen/wasm-bindgen/pull/5413)

* Emscripten output now keeps a `private` class that is only created from
  Rust, such as one converted into a `JsValue` and passed to JS. Every
  generated function that references a class by name now lists it in its
  `__deps`. Previously emcc dropped the class, and calling into it failed with
  `ReferenceError: <Class> is not defined`.
  [#5415](https://github.com/wasm-bindgen/wasm-bindgen/pull/5415)

* Imported methods, static methods and constructors without a `js_class` now
  bind to the `js_name` and `js_namespace` of the type they belong to when that
  type is declared in the same `extern "C"` block. Previously they used the
  type's Rust name, so for example a constructor of
  `#[wasm_bindgen(js_name = CustomName)] type Type;` called `new Type()`.
  [#5391](https://github.com/wasm-bindgen/wasm-bindgen/pull/5391)

* Lists passed from JS to Rust no longer leak memory when an element is
  rejected, such as a value of the wrong type in a `Vec<String>` or
  `Vec<T>` of exported structs, or an invalid value in a `Vec<T>` of a
  numeric enum.
  [#5384](https://github.com/wasm-bindgen/wasm-bindgen/pull/5384)

* An exported function or closure that rejects an argument from JS, such as
  an invalid numeric enum value or an exported struct that is still borrowed,
  no longer leaks its other arguments or leaves an exported object it borrowed,
  including `self`, permanently borrowed. Field setters, `free()` on a
  borrowed object, closures called after being dropped and `FnOnce` closures
  called twice also release what JS passed them. The same holds when the
  generated JS rejects an argument before calling Rust, such as an object of
  the wrong class or a number passed for a `u64`, after copying an earlier
  string or array into Wasm memory.
  [#5388](https://github.com/wasm-bindgen/wasm-bindgen/pull/5388)

* An exported function taking an `Option<JsValue>`, or without reference
  types an owned `JsValue`, no longer leaks an externref table or JS heap
  slot when Wasm rejects a later numeric argument, such as a number passed
  for a `u64`.
  [#5404](https://github.com/wasm-bindgen/wasm-bindgen/issues/5404)

* The test runner works again with `WASM_BINDGEN_NO_DEBUG=1`, so a test suite
  can run against the glue a release build gets. The tests are reached through
  the `__wasm` export, which only debug glue has had since #4879; the new
  `Bindgen::export_wasm` option exports it on its own.
  [#5404](https://github.com/wasm-bindgen/wasm-bindgen/issues/5404)

* An `async` export now converts its arguments when it is called, rather than
  when its future is first polled. A rejected argument rejects the returned
  promise, instead of throwing from the task queue, and an `async` method's
  `self` stays borrowed from the call on, so freeing the object before the
  future runs throws instead of leaving the method with a freed `self`.
  [#5388](https://github.com/wasm-bindgen/wasm-bindgen/pull/5388)

* Reference types are now detected from the runtime's externref intrinsics when
  the `target_features` section is missing, as with `strip = true`. Previously
  such builds skipped the externref transform, and `#[wasm_bindgen(catch)]`
  imports failed with `externref table required for catch wrappers`. A warning
  now recommends running `wasm-opt` on the wasm-bindgen output instead of
  `strip = true`.
  [#5382](https://github.com/wasm-bindgen/wasm-bindgen/pull/5382)

* String enums, numeric enums and dynamic unions with the same name in
  different modules of one crate are now handled like same-named items in
  different crates: two public definitions report that the name is exported
  multiple times, and `private` copies are numbered (`Mode`, `Mode2`, ...).
  Previously `wasm-bindgen` failed with `dynamic union variant descriptor not
  found` or `duplicate enums`.
  [#5381](https://github.com/wasm-bindgen/wasm-bindgen/pull/5381)

* `private` string enums and dynamic unions with the same name in different
  crates can now coexist, numbered like structs and numeric enums.
  [#5381](https://github.com/wasm-bindgen/wasm-bindgen/pull/5381)

* The TypeScript alias for a string enum that is only referenced through a
  dynamic union is now emitted.
  [#5376](https://github.com/wasm-bindgen/wasm-bindgen/pull/5376)

* Attributes on imported statics, such as doc comments, `#[allow(...)]`,
  `#[deprecated]` and `#[cfg(...)]`, are now applied to the generated static
  instead of being dropped.
  [#5377](https://github.com/wasm-bindgen/wasm-bindgen/pull/5377)

* Imported functions and statics from two different `inline_js` snippets no
  longer share one binding when they have the same name and signature. The
  snippet contents are now part of the generated shim name, so each import
  reads its own snippet's export.
  [#3878](https://github.com/wasm-bindgen/wasm-bindgen/issues/3878)

* Imported types with the same Rust name no longer share one `instanceof`
  check when their module, `inline_js` snippet, `js_name` or `js_namespace`
  differ. Imported `static_string` statics with the same name no longer share
  one string.
  [#5352](https://github.com/wasm-bindgen/wasm-bindgen/pull/5352)

* Imported functions with the same name and signature no longer share one
  binding when they differ in how JS is called: `catch`, `variadic`, `final`,
  `slice_to_array`, `suspending`, `experimental_generic_mono`, the method kind
  (`constructor`, `static_method_of`, `getter`, `setter`, `indexing_*`), or a
  `js_name` with characters that a shim name drops. Two
  `experimental_generic_mono` imports that differ only in one of these now
  both bind instead of failing the build.
  [#5352](https://github.com/wasm-bindgen/wasm-bindgen/pull/5352)

* `debugString` handles `bigint` values (e.g. `123n`).
  [#5356](https://github.com/wasm-bindgen/wasm-bindgen/pull/5356)

* Fixed JSPI task pointers being truncated to 32 bits on `wasm64`.
  [#5358](https://github.com/wasm-bindgen/wasm-bindgen/issues/5358)

* Return pointers above 2 GiB on `wasm32` (e.g. thread stacks allocated under
  `+atomics`) are no longer treated as negative offsets in the generated JS,
  which previously threw a `RangeError` on number and string conversions.
  [#5360](https://github.com/wasm-bindgen/wasm-bindgen/pull/5360)

* With `--debug`, passing a value that is not an object with a numeric
  `length`, such as an `ArrayBuffer` or a string, where Rust takes `&[T]`,
  `Vec<T>`, `Box<[T]>` or `Option<Vec<T>>` now throws an error naming the
  expected and received types, instead of silently passing an empty or zeroed
  slice. `&mut [T]` arguments must be a typed array with the same element size
  and the same integer or float kind, since the results are copied back into
  its buffer.
  [#1961](https://github.com/wasm-bindgen/wasm-bindgen/issues/1961)

* Exported function arguments named like an identifier their generated JS
  glue binds or references, such as `wasm`, `ret` or a class name, no longer
  shadow it, which made calling the function throw. Such arguments get a
  numeric suffix in the JS, while the TypeScript definitions keep their name.
  [#3729](https://github.com/wasm-bindgen/wasm-bindgen/issues/3729)

* Getters generated by `getter_with_clone` no longer trigger the
  `clippy::clone_on_copy` lint.
  [#5363](https://github.com/wasm-bindgen/wasm-bindgen/pull/5363)

## [0.2.129](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.128...0.2.129)

### Added

* Added the WebGL extension interface `EXT_polygon_offset_clamp`.
  [#5336](https://github.com/wasm-bindgen/wasm-bindgen/pull/5336)

* Added the `texture-compression-unaligned` variant to `GpuFeatureName`,
  matching the WebGPU specification.
  [#5335](https://github.com/wasm-bindgen/wasm-bindgen/pull/5335)

* Added an Emscripten Target page to the guide covering the
  `wasm32-unknown-emscripten` build flow, including the experimental
  `#[wasm_bindgen(experimental_tokio)]` attribute for driving an exported
  async function on a Tokio event-loop runtime there, gated behind
  `--cfg wasm_bindgen_unstable_tokio`.
  [#5334](https://github.com/wasm-bindgen/wasm-bindgen/pull/5334)

* Added experimental JSPI support on the `wasm32-unknown-emscripten` target,
  gated behind `--cfg wasm_bindgen_unstable_jspi`: `#[wasm_bindgen(jspi)]`,
  `#[wasm_bindgen(suspending)]`, `jspi_block_on_promise` and the JSPI context
  inheritance of `spawn_local` work when linking with `-sJSPI` and
  `-sJSPI_HOOKS` (or `-sREENTRANT_JSPI`). The fibers belong to Emscripten's
  JSPI runtime, which wasm-bindgen integrates with through its lifecycle hook
  exports instead of its own shadow stack management. `jspi` combines with
  `experimental_tokio` into a parked runtime: the export is a promising
  activation running its future with `block_on` on a Tokio runtime whose
  waits are JSPI suspensions, so invocations interleave at every wait.
  [#5333](https://github.com/wasm-bindgen/wasm-bindgen/pull/5333)

### Changed

* Library MSRV bumped from 1.77 to 1.81, per the 2-year MSRV policy.
  [#5257](https://github.com/wasm-bindgen/wasm-bindgen/pull/5257)

### Fixed

* `js-sys`: the `Number` constants no longer trigger deprecation warnings for
  the `core::f64` module constants when building the crate from source.
  [#5351](https://github.com/wasm-bindgen/wasm-bindgen/pull/5351)

* The `wasm_bindgen`, `wasm_bindgen_futures` and `js_sys` crate-path options
  on a `#[wasm_bindgen] impl` block now apply to its methods; previously they
  were ignored there.
  [#5333](https://github.com/wasm-bindgen/wasm-bindgen/pull/5333)

* Struct field getters no longer trigger the `unsafe_op_in_unsafe_fn` lint
  (warn by default in edition 2024) when the field name comes from a
  `macro_rules!` body, for example through `paste!`.
  [#4465](https://github.com/wasm-bindgen/wasm-bindgen/issues/4465)

* The headless test runner now keeps the path of a remote WebDriver URL set
  with variables like `CHROMEDRIVER_REMOTE`. A driver at
  `http://host/wd/hub/` now gets `http://host/wd/hub/session` instead of
  `http://host/session`.
  [#2841](https://github.com/wasm-bindgen/wasm-bindgen/issues/2841)

* The bundler entry module no longer re-exports `#[wasm_bindgen(private)]`
  items from `*_bg.js`, which does not export them.
  [#5343](https://github.com/wasm-bindgen/wasm-bindgen/pull/5343)

* `web-sys`: WebGL extension interfaces declared with `LegacyNoInterfaceObject`
  (`OVR_multiview2`, `WEBGL_multi_draw`, `EXT_polygon_offset_clamp`) now
  generate `is_type_of = |_| false` like their `NoInterfaceObject` counterparts.
  [#5336](https://github.com/wasm-bindgen/wasm-bindgen/pull/5336)

* The blanket `From<E: Error> for JsError` impl is now available without the
  `std` feature, using `core::error::Error`, so `?` works in `no_std` crates.
  [#5029](https://github.com/wasm-bindgen/wasm-bindgen/pull/5029)

* Emscripten output no longer emits the instance reinit machinery, which
  Emscripten's JS compiler rejected (unescaped multi-line `__postset`, and
  `var reinit_scheduled = let ...`): `schedule_reinit()` is a no-op there since
  Emscripten owns instantiation. The closure finalization `__postset` is now
  emitted as an escaped string literal.
  [#5332](https://github.com/wasm-bindgen/wasm-bindgen/pull/5332)

* Updated `walrus` to 0.27.2, fixing `--keep-debug` output that `wasm-opt -g`
  could not process: `.debug_loc` entries for removed code were unparseable
  (`debug_loc error`), and `DW_AT_high_pc` was re-encoded as variable-width
  `udata` (`compile unit size was incorrect`).
  [#5328](https://github.com/wasm-bindgen/wasm-bindgen/pull/5328)

* The headless test runner no longer hangs on a WebDriver that never answers, or on
  a browser holding the driver's stdio pipes open.
  [#5338](https://github.com/wasm-bindgen/wasm-bindgen/pull/5338)

* The CLI's schema version mismatch error now names the input Wasm file and
  the path of the running `wasm-bindgen` binary.
  [#4430](https://github.com/wasm-bindgen/wasm-bindgen/issues/4430)

* `#[wasm_bindgen(inspectable)]` on a tuple struct no longer generates invalid
  JavaScript. The generated `toJSON` now reads the `0`, `1`, ... fields as
  `this["0"]` instead of `this.0`.
  [#2573](https://github.com/wasm-bindgen/wasm-bindgen/issues/2573)

## [0.2.128](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.127...0.2.128)

### Added

* Added `OffscreenCanvas` overloads for the WebGL `texImage2D`, `texSubImage2D`,
  `texImage3D` and `texSubImage3D` functions, matching the `TexImageSource`
  typedef in the WebGL specification.
  [#5312](https://github.com/wasm-bindgen/wasm-bindgen/pull/5312)

* Added `--split-debug-info` to the CLI. This option extracts the DWARF debug
  info to a separate `*_bg.debug.wasm` file. Use `--debug-info-url` to set
  the recorded URL for the debug info. [#5279](https://github.com/wasm-bindgen/wasm-bindgen/pull/5279)

* Added `#[wasm_bindgen(experimental_generic_mono)]` for imported functions,
  which binds a generic import once per monomorphisation instead of erasing
  its type parameters to `JsValue`. It can be applied to an individual import
  or to a whole `extern "C"` block, which every generic function in the block
  then inherits. Each instantiation gets its own descriptor, so arguments and
  return values are marshalled at their concrete types (a `u32` crosses as a
  number, a `String` as a string) rather than being boxed. Trait bounds,
  `where` predicates (including higher-ranked ones), associated-type
  projections, lifetime parameters, argument-position `impl Trait`, raw
  callbacks with owned generic inputs and returns, `async`, `catch`, and
  `slice_to_array` are all supported; see
  [the guide](https://wasm-bindgen.github.io/wasm-bindgen/reference/attributes/on-js-imports/experimental_generic_mono.html)
  for the supported surface and the shapes that are rejected. The attribute
  is experimental and may change as it stabilizes.
  [#5230](https://github.com/wasm-bindgen/wasm-bindgen/pull/5230)
  [#5272](https://github.com/wasm-bindgen/wasm-bindgen/pull/5272)
  [#5314](https://github.com/wasm-bindgen/wasm-bindgen/pull/5314)

* Added the experimental, sealed `JsStringLike` marker trait — implemented for
  `String`/`&str` (and `js_sys::JsString`/`&js_sys::JsString` in `js-sys`) —
  as a bound for `experimental_generic_mono` imports that accept any string
  shape at its native wire format.

* `#[wasm_bindgen(experimental_generic_mono)]` now supports class-level generic
  parameters: an imported *type* that is itself generic (`type Holder<T>`),
  used as a method receiver (`this: &Holder<T>`), or as the return type of a
  constructor or self-returning static method (`fn new<T>(value: T) ->
  Holder<T>`). See [Class-level generics](https://wasm-bindgen.github.io/wasm-bindgen/reference/attributes/on-js-imports/experimental_generic_mono.html#class-level-generics)
  in the guide.
  [#5290](https://github.com/wasm-bindgen/wasm-bindgen/pull/5290)

* A generic imported type used as a method receiver or a constructor's return
  type may now carry concrete generic arguments (`this: &Holder<u32>`,
  `this: &Holder<u32, T>`). The arguments are re-emitted as written, so the
  generated method hangs off `impl Holder<u32>` rather than the class's own
  parameter defaults.
  [#5290](https://github.com/wasm-bindgen/wasm-bindgen/pull/5290)

* Added experimental JSPI (JS Promise Integration) support: using it emits a
  compiler warning noting the experimental status.
  Supports `#[wasm_bindgen(jspi)]` on exports (sync or `async`), within which
  a `#[wasm_bindgen(suspending)]` import call can suspend to the JS event
  loop until its `Promise` settles. `js_sys::futures::jspi_block_on_promise`
  also suspends on any `Promise` inside a synchronous function, while
  `spawn_local` is context-aware: tasks spawned from within a JSPI context
  support synchronous JSPI suspensions throughout their call trees.
  Compatible with `catch` (rejections as `Err`), `async`, and
  `panic=unwind`.
  [#5193](https://github.com/wasm-bindgen/wasm-bindgen/pull/5193)

* Added a `--ts-typed-array-buffers` CLI flag to declare owned typed-array
  return values (e.g. `Vec<u8>`) as `Uint8Array<ArrayBuffer>` in generated
  TypeScript, since they are always copied into a fresh, non-shared
  `ArrayBuffer`. Requires TypeScript 5.7+.
  [#5263](https://github.com/wasm-bindgen/wasm-bindgen/pull/5263)

### Changed

* Export shim symbols are now mangled with a per-crate hash, so identically
  named exports from different crates (or two versions of one crate) no
  longer fail the link with duplicate-symbol errors; the CLI restores the
  canonical names in the final module. Same-named `#[wasm_bindgen(private)]`
  structs/enums now coexist (numbered `Name`, `Name2`, ... internally in the
  generated bindings), while genuinely conflicting public exports are
  reported as a wasm-bindgen error instead of a wasm-ld failure. Requires
  matching `wasm-bindgen` and CLI versions (schema bump).
  [#2247](https://github.com/wasm-bindgen/wasm-bindgen/issues/2247)

* Setting `js_namespace` on both an `extern "C"` block and an item inside it
  is now a hard error. Nested paths must be written in a single attribute,
  e.g. `js_namespace = ["a", "b"]`. The previous behavior silently dropped
  the block-level namespace.
  [#4324](https://github.com/wasm-bindgen/wasm-bindgen/issues/4324)

* Changed WebGPU `setImmediates` APIs to take immutable u8 slice.
  [#5289](https://github.com/wasm-bindgen/wasm-bindgen/pull/5289)

* Changed Web Bluetooth `writeValue` / `writeValueWithResponse` /
  `writeValueWithoutResponse` and WebUSB `controlTransferOut` / `transferOut`
  / `isochronousTransferOut` APIs to take immutable u8 slices.
  [#5309](https://github.com/wasm-bindgen/wasm-bindgen/pull/5309)

* Emscripten glue no longer reads `wasmExports['name']` inline inside inner
  functions. It now references the asmjs-mangled identifiers emcc's own
  top-level `assignWasmExports` receiving code binds for every wasm export
  (e.g. `___wbindgen_malloc`, `___wbindgen_externrefs`), which are the
  canonical DCE-graph pairs: wasm-metadce keeps exactly the exports the
  included glue uses (previously internal exports and the externref table
  could be stripped or left unrenamed by the import/export minifier at `-O2`,
  breaking at runtime). Hoisted classes are now emitted as `=`-prefixed
  string value snippets so jsifier declares them as
  `export var Class = class Class {...}` instead of an `export class`
  declaration, which crashes emcc's acorn-optimizer under
  `-sMODULARIZE=instance`.

### Fixed

* C-style `#[wasm_bindgen]` enums in `Vec<T>` / `Box<[T]>` now generate
  TypeScript and JSDoc as `EnumName[]` instead of `any[]`.
  [#5321](https://github.com/wasm-bindgen/wasm-bindgen/pull/5321)

* Fixed `js-sys` failing to compile with `no_std` and the
  `futures-core-03-stream` feature enabled, since the feature unconditionally
  pulled in `futures-util/std`. The `std` feature of `futures-util` is now only
  enabled by the `js-sys` `std` feature.
  [#5322](https://github.com/wasm-bindgen/wasm-bindgen/pull/5322)

* The thread-bootstrap transform is now skipped in Emscripten mode, where the
  Emscripten runtime owns pthread startup and TLS. It previously ran on any
  module with shared memory and aborted the build (`failed to find
  __wasm_init_tls`), since Emscripten's linker had already consumed the
  synthetic symbols it looks for.
  [#5315](https://github.com/wasm-bindgen/wasm-bindgen/pull/5315)

* Fixed conflicting deprecation messages on `web-sys` dictionary fields that
  are themselves deprecated: the deprecated builder-style method no longer
  points at an equally-deprecated setter, and the WebAuthn fields removed from
  the specification (such as `PublicKeyCredentialRpEntity`'s `icon`) now state
  why they are deprecated.
  [#5302](https://github.com/wasm-bindgen/wasm-bindgen/issues/5302)

* `#[wasm_bindgen]` on a struct now reports an actionable error when the path
  to the `wasm_bindgen` crate cannot be resolved (e.g. when `wasm-bindgen` is
  only a transitive dependency through `web-sys`), instead of a confusing
  recursion limit error.
  [#5295](https://github.com/wasm-bindgen/wasm-bindgen/issues/5295)

* Fixed `js_namespace` exports missing from the bundler target's entry module
  re-export list, making namespaces unreachable when importing the package.
  [#5267](https://github.com/wasm-bindgen/wasm-bindgen/issues/5267)

* The CLI now reports an actionable error when the `__wasm_bindgen_unstable`
  custom section is missing from a module that still contains wasm-bindgen
  shims (e.g. stripped by `llvm-objcopy --strip-all`, which removes all custom
  sections since LLVM 23), instead of the confusing
  ``import of `X` doesn't have an adapter listed``.
  [#5268](https://github.com/wasm-bindgen/wasm-bindgen/issues/5268)

* The generated `&T` handle conversions (`IntoWasmAbi`/`OptionIntoWasmAbi`) for
  an imported type with lifetime parameters (`type Holder<'a, T>`) no longer
  reuse `'a` for the reference itself. Previously the impl header declared only
  a fresh `'a` plus the type's *type* parameters, so a type whose lifetime was
  not literally named `'a` failed with `E0261` against generated code, and one
  that was named `'a` had its lifetime forced to unify with the borrow of
  `&self` — surfacing as `E0521` whenever a generic method also had to resolve
  through the same impl.
  [#5290](https://github.com/wasm-bindgen/wasm-bindgen/pull/5290)

* An inline lifetime bound on a generic import (`fn f<'a: 'b, 'b, T>(..)`) is no
  longer dropped from the generated wrapper. Previously the bound was lost while
  the generated shim still declared it, so calling the import failed with
  "lifetime may not live long enough" reported against generated code.
  [#5290](https://github.com/wasm-bindgen/wasm-bindgen/pull/5290)

* A type-parameter default on a `#[wasm_bindgen(experimental_generic_mono)]` import is no
  longer silently ignored. It has no meaning there (every instantiation gets its
  own shim, so there is no single one to default) and rustc's own
  `invalid_type_param_default` lint cannot see it, since nothing of the original
  signature survives expansion; it is now rejected with the same
  `defaults for generic parameters are not allowed here` diagnostic rustc gives.
  Defaults on the type-erasure generic path are unaffected, where they remain
  meaningful.
  [#5290](https://github.com/wasm-bindgen/wasm-bindgen/pull/5290)

* Fix `js-sys` wasm64 build with `atomics` feature.
  [#5274](https://github.com/wasm-bindgen/wasm-bindgen/issues/5274)

* Declare `initSync` in the generated TypeScript definitions for
  `--target no-modules`, matching the `wasm_bindgen.initSync` function that
  the JS output already exposes.
  [#5284](https://github.com/wasm-bindgen/wasm-bindgen/issues/5284)

* Removed the last panicking code paths from `externref` table management:
  `RefCell::borrow_mut()` embedded panic location data (including the source
  path string) in `.rodata` of optimized builds, which not even `wasm-opt`
  could remove.
  [#5292](https://github.com/wasm-bindgen/wasm-bindgen/issues/5292)

* Fix `--no-modules-global` being ignored: the custom global name is now used
  for the generated JS binding and TypeScript declarations, and the name is
  validated as a JS identifier.
  [#5286](https://github.com/wasm-bindgen/wasm-bindgen/issues/5286)

## [0.2.127](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.126...0.2.127)

### Added

* [Navigation API](https://developer.mozilla.org/en-US/docs/Web/API/Navigation_API)
  to `web-sys` [#5247](https://github.com/wasm-bindgen/wasm-bindgen/pull/5247)

* Added `riscv64gc-unknown-linux-gnu` release artifacts.
  [#5265](https://github.com/wasm-bindgen/wasm-bindgen/pull/5265)

* Added `JsNullable<T>`, modeling WebIDL nullable types (`T | null`). Both
  `null` and `undefined` are treated as absent, per WebIDL's ECMAScript
  conversion rules; the canonical empty value produced from Rust is `null`.
  `web-sys` now uses `JsNullable<T>` instead of `JsOption<T>` for nullable
  types nested inside generics (e.g. `Promise<GpuError?>` from
  `GPUDevice.popErrorScope()`), fixing spec-defined `null` resolutions being
  treated as present values under `JsOption<T>`'s strict undefined-only
  semantics. `JsNullable<T>` participates in the same upcast lattice as
  `JsOption<T>` (including contravariant closure argument casts), and
  additionally upcasts from `Null` and from `JsOption<T>` itself. Imported
  extern types now also upcast into `JsOption<JsValue>` and
  `JsNullable<JsValue>`, so catch-all nullable closures can be used where a
  typed callback is expected.
  [#5234](https://github.com/wasm-bindgen/wasm-bindgen/issues/5234)

### Changed

* Emscripten output now marks public exports (free functions, classes, enums,
  and namespace roots) with the `__export: true` and `__force: true` symbol
  attributes on their `addToLibrary` entries, instead of mutating
  `EXPORTED_FUNCTIONS` and pushing to `extraLibraryFuncs` at library-load time.
  The `$initBindgen` init closure is kept via `__force: true`, and private
  symbols (including namespace leaves) carry neither attribute — they remain
  reachable through `__deps`. Requires an emscripten with `__export`/`__force`
  symbol-attribute support.

* Updated WebGPU bindings to the August 2026 spec, including the new
  `GPUCommandEncoder::copy_buffer_to_buffer` overloads and `setImmediates`.
  [#5246](https://github.com/wasm-bindgen/wasm-bindgen/pull/5246)

* Unstable API overload names now elide name tokens shared by every overload
  variant: `LockManager::request_with_callback` is now `request`, and
  `request_with_options_and_callback` is now `request_with_options`.
  [#5246](https://github.com/wasm-bindgen/wasm-bindgen/pull/5246)

### Fixed

* The `name` property of the JS error thrown for `panic=unwind` is now set from
  a string literal instead of `PanicError.name`, so it survives minification.
  [#5260](https://github.com/wasm-bindgen/wasm-bindgen/issues/5260)

* Fixed Emscripten builds using pthreads failing to link.
  [#5254](https://github.com/wasm-bindgen/wasm-bindgen/pull/5254)

* `__wbg_load` in web targets now throws a clear error including the HTTP
  status and URL when given a non-ok fetch `Response`, instead of surfacing a
  misleading MIME-type or Wasm-magic-number error.
  [#5256](https://github.com/wasm-bindgen/wasm-bindgen/pull/5256)

* Restored `__stack_pointer` when an exception unwinds out of a wasm export,
  preventing repeated `panic = "unwind"` calls from leaking shadow-stack frames
  until the shadow stack is exhausted and calls trap. Node reports
  `memory access out of bounds`; poisoned instances can instead report
  `Module terminated`.
  [#5244](https://github.com/wasm-bindgen/wasm-bindgen/pull/5244)

* `slice_to_array` on a `&mut` slice (which silently discarded JS's writes) or
  on a slice with a generic element type is now a compile error, and strings
  and arrays received by JS (e.g. a `Vec<String>` return value) no longer make
  a redundant copy of the freshly built value.
  [#5261](https://github.com/wasm-bindgen/wasm-bindgen/pull/5261)

* Fixed `async` imports with non-JS-handle resolved types (e.g.
  `async fn f() -> u32;`) silently producing garbage since 0.2.109: the
  descriptor named the resolved type instead of the `Promise` handle that
  actually crosses the ABI.
  #[5249](https://github.com/wasm-bindgen/wasm-bindgen/pull/5249)

* Fixed `catch` imports returning `i64`/`u64` throwing a `TypeError` (and
  panicking in `__wbindgen_exn_store`) when the JS import throws, since the
  `handleError` catch path returned `undefined` which cannot be converted to
  a Wasm `i64`.
  [#5238](https://github.com/wasm-bindgen/wasm-bindgen/pull/5238)

* `js_namespace` is now part of an imported function's and imported static's
  generated shim name. Two imports with identical Rust signatures that differed
  *only* in their `js_namespace` hashed to the same `__wbg_<name>_<hash>`
  symbol, so they were treated as one binding and one of the two call sites
  silently invoked the wrong JS value.
  [#5250](https://github.com/wasm-bindgen/wasm-bindgen/pull/5250)

* Macro hygiene fixes - `slice_to_array` now works in `#![no_std]` crates.
  Generated code no longer names `core` or `std` unqualified.
  [#5251](https://github.com/wasm-bindgen/wasm-bindgen/pull/5251)

* Fixed length prefixes in descriptor strings to count `char`s rather than
  UTF-8 bytes, so non-ASCII names in `js_name`/`typescript_type` no longer
  panic the CLI or mis-bind the generated bindings.
  [#5248](https://github.com/wasm-bindgen/wasm-bindgen/pull/5248)

* Fixed threaded Wasm memory layout to reserve wasm-bindgen's internal thread
  page after the module's original initial memory instead of at `__heap_base`,
  avoiding overlap with allocators that resolve `__heap_base`/`__heap_end` at
  link time and treat that range as preexisting heap space.
  [#5225](https://github.com/wasm-bindgen/wasm-bindgen/pull/5225)

* Emscripten output now reaches wasm exports through emscripten's `wasmExports`
  object using bracket (string-literal) access (`wasmExports['__wbindgen_start']`)
  instead of a local `wasm` alias with dot access. `wasmExports['name']` is the
  form emcc's DCE graph roots and its import/export minifier renames in the JS
  and the wasm together, so the glue now survives and stays consistent under
  `-O3`/`-Os` (previously the export names were minified without updating the JS
  call sites, e.g. `__wbindgen_start is not defined`).

* The emscripten detection marker static is no longer leaked as public API.
  [#5220](https://github.com/wasm-bindgen/wasm-bindgen/pull/5220)
  [#5222](https://github.com/wasm-bindgen/wasm-bindgen/pull/5222)

## [0.2.126](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.125...0.2.126)

### Changed

* Emscripten output now hoists every clean export (free functions, classes,
  enums, plus their finalization registries and string-enum tables) out of the
  `$initBindgen` init closure into its own top-level `addToLibrary` symbol and
  self-registers it into `EXPORTED_FUNCTIONS`. emscripten then emits the clean
  API (`add`, `Counter`, ...) as named ESM exports under `-sMODULARIZE=instance`
  and as `Module.<name>` properties (via each symbol's `__postset`) in factory
  mode, with no extra sidecar files. Namespaced exports are reached through
  their namespace root (e.g. `app`), assembled in the root symbol's `__postset`.
  User module/inline-js imports are now wired as `addToLibrary` shims (they were
  previously dropped, since emcc resolves imports only against `env`), and their
  ESM-imported bindings are `__wbg_`-prefixed to avoid colliding with emcc
  runtime names such as `Module`/`HEAP8`.
  [#5210](https://github.com/wasm-bindgen/wasm-bindgen/pull/5210)

### Fixed

* The descriptor interpreter now follows emscripten `invoke_*` trampolines.
  emscripten's exception/longjmp lowering rewrites direct calls into indirect
  calls through the function table wrapped in imported `invoke_*(fnptr, ..args)`
  helpers, including the describe helpers a descriptor function must reach. The
  interpreter resolves `fnptr` against the reconstructed function table, forwards
  the trailing arguments, and evaluates the surrounding "did it throw?" control
  flow (`if`/`else`, `loop`, `br_table`), so descriptors are interpreted
  correctly on emscripten builds with unwinding/longjmp enabled.
  [#5215](https://github.com/wasm-bindgen/wasm-bindgen/pull/5215)

* Relaxed alignment requirement for 8-byte types.
  [#5204](https://github.com/wasm-bindgen/wasm-bindgen/pull/5204)
* Fixed compilation with `(feature = "std", panic = "unwind", target_feature = "atomics")`
  and prevented a `Task` leak when a future unwinds out of `poll` (via a Rust
  panic or a foreign JS exception) in both the single-threaded and
  multi-threaded executors.
  [#5214](https://github.com/wasm-bindgen/wasm-bindgen/pull/5214)

* Headless Chrome/Edge tests now surface the WebDriver's own error message when
  session creation fails (e.g. a chromedriver/Chrome version mismatch) instead
  of a confusing `http status: 404`.
  [#5211](https://github.com/wasm-bindgen/wasm-bindgen/pull/5211)

### Removed

## [0.2.125](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.123...0.2.125)

### Added

* Added the `--force-enable-abort-handler` CLI flag, which emits the hard-abort
  detection and `set_on_abort` machinery on `panic=abort` builds. With
  `panic=unwind` this machinery is generated automatically; the flag does
  nothing there.
  [#5191](https://github.com/wasm-bindgen/wasm-bindgen/pull/5191)

### Changed

* Made the internal `__wbindgen_destroy_closure` export private in the Rust API.
  [#5196](https://github.com/wasm-bindgen/wasm-bindgen/pull/5196)

## [0.2.123](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.122...0.2.123)

### Added

* Added the `maxAge` attribute to the `CookieInit` dictionary in `web-sys`,
  matching the current Cookie Store API specification.
  [#5169](https://github.com/wasm-bindgen/wasm-bindgen/pull/5169)

* The js-sys futures codegen opt-in can now also be enabled via the
  `WASM_BINDGEN_USE_JS_SYS=1` environment variable, in addition to
  `--cfg=wasm_bindgen_use_js_sys`. This works on stable when `--target`
  is in use, where Cargo does not propagate the cfg to host proc-macros.
  [#5164](https://github.com/wasm-bindgen/wasm-bindgen/pull/5164)

### Changed

* `JsOption<T>` now treats only `undefined` as empty, aligning it with
  TypeScript's strict `T | undefined` semantics and with `Option<T>`'s wire
  shape (`None` ↔ `undefined`). Previously `is_empty`, `as_option`,
  `into_option`, `unwrap`, `expect`, `unwrap_or_default`, and
  `unwrap_or_else` treated both `null` and `undefined` as absent; JS `null`
  is now a distinct present value. The `impl<T> UpcastFrom<Null> for
  JsOption<T>` is removed (`Undefined` still models absence), and the
  `Debug`/`Display` absent placeholder changed from `"null"` to
  `"undefined"`. Code relying on `null → None` should return `undefined`
  from the JS side, or check explicitly with
  `val.as_option().filter(|v| !v.is_null())`.
  [#5170](https://github.com/wasm-bindgen/wasm-bindgen/pull/5170)

### Fixed

* Removed invalid `js_sys::Array<T>` to `js_sys::ArrayTuple<(...)>` upcasts.
  `ArrayTuple` encodes a fixed tuple arity, while a plain JavaScript array does
  not prove that arity statically.

* Fixed incorrect variance in `&mut` reference upcasting. `&mut T` upcasts
  were covariant in the pointee, so a `&mut T` could be widened to a `&mut`
  of a supertype and used to write back a value the original type would not
  accept, leaving a reference whose static type no longer matches the value
  it points to. Mutable references are now *invariant* in their pointee:
  `&mut T` only upcasts to `&mut Target` when both `Target: UpcastFrom<T>`
  and `T: UpcastFrom<Target>` hold. This rejects the invalid widening but is
  a breaking change for callers that relied on widening `&mut` references.
  [#5176](https://github.com/wasm-bindgen/wasm-bindgen/issues/5176)

* Fixed WASI targets (`wasm32-wasip1`/`wasm32-wasip2`) emitting unresolved
  `__wbindgen_placeholder__` imports, which broke component linking. The
  codegen and runtime gates now exclude `target_os = "wasi"` (restoring the
  pre-0.2.115 stub behavior), including the `panic = "unwind"` paths in
  `wasm-bindgen-futures`.
  [#5175](https://github.com/wasm-bindgen/wasm-bindgen/pull/5175)

* Fixed a panic ("Unhandled load width 8") in the descriptor interpreter when
  processing `-Cinstrument-coverage`-instrumented modules, unblocking
  `cargo llvm-cov --target wasm32-unknown-unknown` for crates whose describe
  helpers get instrumented.
  [#5179](https://github.com/wasm-bindgen/wasm-bindgen/pull/5179)

* Fixed `main` silently never running on wasm64 for bin crates.
  [#5181](https://github.com/wasm-bindgen/wasm-bindgen/pull/5181)

## [0.2.122](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.121...0.2.122)

### Notices

* Threading support now requires `-Clink-arg=--export=__heap_base` to be set
  in `RUSTFLAGS` for nightly toolchains from 2026-05-06 onward, after
  [rust-lang/rust#156174](https://github.com/rust-lang/rust/pull/156174)
  removed the implicit `__heap_base`/`__data_end` exports on `wasm*`
  targets. Atomics CI, CLI reference tests, and the `nodejs-threads`,
  `raytrace-parallel`, and `wasm-audio-worklet` examples have been
  updated to pass `--export=__heap_base` explicitly. The flag is
  backward-compatible with older nightlies.

* `-Cpanic=unwind` on wasm targets now emits modern (exnref) exception
  handling by default after
  [rust-lang/rust#156061](https://github.com/rust-lang/rust/pull/156061),
  and requires Node.js 22.22.3+ (for `WebAssembly.JSTag`). Legacy EH wasm
  can still be produced on current nightlies by adding
  `-Cllvm-args=-wasm-use-legacy-eh` to `RUSTFLAGS`; Node.js 20 may be
  supported with legacy exception handling, with a tracking issue in
  [#5151](https://github.com/wasm-bindgen/wasm-bindgen/issues/5151).

### Added

* Implemented `TryFromJsValue` for `Vec<T>` where `T: TryFromJsValue`.
  A JS value converts when it is a real `Array` (per `Array.isArray`)
  and every element converts via `T::try_from_js_value`. This composes
  recursively (`Vec<Vec<String>>`, `Vec<Option<T>>`) and works for any
  `T` with a `TryFromJsValue` impl, including primitives, `String`,
  `JsValue`, and `JsCast` types. Array-likes (objects with `length` and
  numeric indices) are intentionally rejected to mirror the static ABI
  representation used by `js_value_vector_from_abi`.

* New `extends_js_class` and `extends_js_namespace` attributes on
  exported structs to allow defining the parent `js_class` name when
  it has been customized by `js_name` and the parent's own `js_namespace`
  as well in turn. New validation is added at code generation time that
  will now catch these cases instead of emitting invalid code. Example:

  ```rust
  #[wasm_bindgen(js_name = "Animal", js_namespace = zoo)]
  pub struct AnimalImpl { /* ... */ }

  #[wasm_bindgen(
      extends = AnimalImpl,
      extends_js_class = "Animal",
      extends_js_namespace = zoo,
  )]
  pub struct DogImpl { /* ... */ }
  ```
  [#5154](https://github.com/wasm-bindgen/wasm-bindgen/pull/5154)

### Changed

* When an exported struct uses `js_namespace`, the corresponding value
  must now be repeated on every `impl` block. Previously the impl-side
  defaults silently worked resulting in inconsistent emission. Example:

  ```rust
  // Before:
  #[wasm_bindgen(js_namespace = "default")]
  pub struct Counter { /* ... */ }

  #[wasm_bindgen]              // worked, but fragile
  impl Counter { /* ... */ }

  // After:
  #[wasm_bindgen(js_namespace = "default")]
  pub struct Counter { /* ... */ }

  #[wasm_bindgen(js_namespace = "default")]   // now required
  impl Counter { /* ... */ }
  ```
  To ease this transition for `js_namespace` usage, diagnostic
  messages now include hints for missing namespaces for easier
  fixing.

  [#5154](https://github.com/wasm-bindgen/wasm-bindgen/pull/5154)

### Fixed

* Fixed the descriptor interpreter panicking on `Br` and `BrIf`
  instructions emitted by recent nightly compilers when building with
  `panic=unwind`.
  [#5158](https://github.com/wasm-bindgen/wasm-bindgen/pull/5158)

* Emscripten output now works against vanilla upstream emscripten without
  requiring a fork. Dependency tracking, `HEAP_DATA_VIEW` setup,
  function-decl intrinsic inlining, catch-wrapper gating, and imported
  global handling have all been corrected; ESM imports
  (`#[wasm_bindgen(module = "...")]` and snippets) are emitted to a
  sidecar `library_bindgen.extern-pre.js` consumers pass to emcc via
  `--extern-pre-js`; namespaced exports (`js_namespace = [...]` on a
  struct/impl) now attach to `Module.<segments>` instead of emitting
  top-level `export const` (which emcc's library evaluator rejects);
  the generated `.d.ts` for namespaced exports is now valid TypeScript
  (mangled identifiers stay module-internal via `declare class` /
  `declare enum` / `declare function` plus `export { BindgenModule };`
  to mark the file as a module; no spurious unqualified `Calc:`
  property on `BindgenModule` for namespaced items; namespace shapes
  land as plain interface members (`app: { math: { Calc: typeof
  app__math__Calc } };`) instead of the previously-emitted `export
  let app: { ... };` which was invalid TS1131 syntax inside an
  interface body).
  [#5156](https://github.com/wasm-bindgen/wasm-bindgen/pull/5156)

* Fixed a duplicate phantom class being emitted for an exported struct
  renamed via `js_name` (Rust ident != JS class name) and/or placed in a
  `js_namespace`, when the struct crosses the boundary as a `JsValue`
  (e.g. via `.into()`). The `WrapInExportedClass` / `UnwrapExportedClass`
  imports were keyed by the Rust ident rather than the qualified JS name
  that `exported_classes` is keyed by (a regression from #5154), so a
  fresh empty class entry was minted and emitted alongside the real one,
  with a `free()` referencing a nonexistent wasm export. Riding the
  same release's #5154 wire-format bump, the now-vestigial `rust_name`
  field is dropped from the schema and the namespace-qualified name is
  no longer cached on `AuxStruct`, `AuxEnum`, or `ExportedClass`
  (derived on demand from `(name, js_namespace)`), collapsing three
  fallback chains that only papered over the pre-#5154 keying.

  [#5160](https://github.com/wasm-bindgen/wasm-bindgen/pull/5160)

## [0.2.121](https://github.com/rustwasm/wasm-bindgen/compare/0.2.120...0.2.121)

### Added

* Added the `slice_to_array` attribute for imported JS functions,
  which makes a `&[T]` (or `Option<&[T]>`) argument arrive on the JS
  side as a plain `Array` rather than a typed array — without
  changing the Rust-side `&[T]` signature. Useful when binding JS
  APIs that take `T[]` rather than `TypedArray<T>`. For primitive
  element kinds the wire is the same zero-copy borrow used by plain
  `&[T]`, with the JS-side shim wrapping the view in `Array.from(...)`
  to materialise the `Array` — no extra allocation. For `String`,
  `JsValue`, and JS-imported element types the Rust side builds a
  fresh `[u32]` index buffer that JS reads and frees, with per-element
  `&T -> JsValue` (refcount bump for handle-shaped types). No `T:
  Clone` bound is required. The attribute can be set per-fn
  (`#[wasm_bindgen(slice_to_array)] fn ...`) or per-block on an
  `extern "C" { ... }` declaration to apply to every imported function
  in that block. `&[ExportedRustStruct]` remains unsupported (use
  owned `Vec<T>` for that). Has no effect on exported functions;
  default `&[T]` (typed-array view / memory borrow) and owned
  `Vec<T>` semantics are unchanged for callers that didn't opt in.
  See the
  [`slice_to_array` guide page](reference/attributes/on-js-imports/slice_to_array.html).
  [#5145](https://github.com/wasm-bindgen/wasm-bindgen/pull/5145)

* Added `js_sys::AggregateError` bindings (constructor, `errors` getter, and
  `new_with_message` / `new_with_options` overloads). `AggregateError` represents
  multiple unrelated errors wrapped in a single error, e.g. as thrown by
  `Promise.any` when all input promises reject, along with `js_sys::ErrorOptions`,
  accepted by built-in error constructors. `ErrorOptions::new(cause)`
  constructs an instance pre-populated with `cause`, and `get_cause` /
  `set_cause` provide typed access to the property. All standard error
  constructors that previously took only a `message` (`EvalError`,
  `RangeError`, `ReferenceError`, `SyntaxError`, `TypeError`, `URIError`,
  `WebAssembly.CompileError`, `WebAssembly.LinkError`,
  `WebAssembly.RuntimeError`) now expose a `new_with_options(message,
  &ErrorOptions)` overload, and `Error` gains
  `new_with_error_options(message, &ErrorOptions)` alongside the existing
  untyped `new_with_options`. `AggregateError::new_with_options` also takes
  `&ErrorOptions`.
  [#5139](https://github.com/wasm-bindgen/wasm-bindgen/pull/5139)

* Added inheritance for Rust-exported types: an exported struct may
  declare `#[wasm_bindgen(extends = Parent)]` to inherit from another
  exported `#[wasm_bindgen]` struct. The macro injects a hidden
  `parent: wasm_bindgen::Parent<Parent>` field (a refcounted cell around
  the parent value) and emits `class Child extends Parent` in the
  generated JS / `.d.ts`. The child gets an `AsRef<Parent<Parent>>` impl
  for the direct parent, and threads per-class pointer slots through
  the wasm ABI so that `instanceof Parent` is true and parent methods
  dispatch soundly via the JS prototype chain. From inside child
  methods, parent data is reached via `self.parent.borrow()` /
  `self.parent.borrow_mut()`. See the new
  [`extends` guide page](reference/attributes/on-rust-exports/extends.html).
  [#5120](https://github.com/wasm-bindgen/wasm-bindgen/pull/5120)

* Added `js_sys::FinalizationRegistry` bindings (constructor, `register`,
  `register_with_token`, and `unregister`). The cleanup callback parameter
  is typed as `&Function<fn(JsValue) -> Undefined>`, so closures created via
  `Closure::new` can be passed using `Function::from_closure` (for owned
  closures retained by JS) or `Function::closure_ref` (for borrowed scoped
  closures). Pairs with the existing `js_sys::WeakRef` bindings.
  [#5140](https://github.com/wasm-bindgen/wasm-bindgen/pull/5140)

* Added support for well-known symbols in `js_name`, `getter`, and
  `setter` via the explicit bracket-string form
  `"[Symbol.<name>]"`. This works for imported and exported methods,
  fields, getters, and setters. For example,
  `#[wasm_bindgen(js_name = "[Symbol.iterator]")]` on an exported method
  generates `[Symbol.iterator]() { ... }` on the generated JS class, and
  the same syntax works for `getter` / `setter` and for imported items.
  [#4230](https://github.com/wasm-bindgen/wasm-bindgen/pull/4230)

* Added level 2 bindings for `ViewTransition` to `web-sys`.
  [#5138](https://github.com/wasm-bindgen/wasm-bindgen/pull/5138)

* Add support for dynamic unions: a `#[wasm_bindgen]` enum that mixes string-literal
  variants with single-field tuple variants is now exported as an untagged TypeScript
  union and dispatched dynamically at the JS↔Rust boundary. The new enum-level
  `#[wasm_bindgen(fallback)]` attribute makes the last tuple variant an
  unconditional catch-all, supporting unions whose trailing variant has no
  runtime check (e.g., interface-only imports). String enums and dynamic
  unions now emit `export type` (was bare `type`) so the alias is a named
  export, and both honour the `private` flag to suppress the keyword.
  [#4734](https://github.com/wasm-bindgen/wasm-bindgen/pull/4734)
  [#2153](https://github.com/wasm-bindgen/wasm-bindgen/issues/2153)
  [#2088](https://github.com/wasm-bindgen/wasm-bindgen/issues/2088)

### Fixed

* `From<Promise<T>> for JsFuture<T>` and `IntoFuture for Promise<T>` now
  accept any `T: FromWasmAbi` (rather than `T: JsGeneric`), letting
  imported `async fn`s return dynamic-union enums.

* `TryFromJsValue` for C-style enums no longer accepts non-numeric values
  via JS unary `+` coercion. Previously calling `dyn_into::<MyEnum>()` on
  a string would silently coerce it via `+"foo"` (yielding `NaN`, then
  `NaN as u32 = 0`) and could match a discriminant by accident; the
  conversion now returns `None` for any value that is not a JS number.
  [#4734](https://github.com/wasm-bindgen/wasm-bindgen/pull/4734)

* Fix compilation failure with `no_std` + `release`
  [#5134](https://github.com/wasm-bindgen/wasm-bindgen/pull/5134)

* Raw identifiers (`r#name`) on enums, enum variants, extern types, statics,
  and `impl` blocks no longer leak the `r#` prefix into generated JS / TS
  output and shim names. The Rust-side identifier and the JS-side name are
  now tracked separately for enum variants, and all known identifier
  fallback paths apply `Ident::unraw()` so e.g.
  `pub enum r#Enum { r#A }` generates `Enum.A` instead of producing
  syntactically invalid JS.
  [#4323](https://github.com/wasm-bindgen/wasm-bindgen/pull/4323)

* Using the `-C panic=unwind` option when building for the bundler target
  would produce invalid JS.
  [#5142](https://github.com/wasm-bindgen/wasm-bindgen/pull/5142)

### Changed

* `js_sys::DataView` now implements the `js_sys::TypedArray` trait. A
  `FIXME` notes that the trait should be renamed to `ArrayBufferView` in
  the next major release to better reflect the WebIDL spec name covering
  both `DataView` and the typed-array types.
  [#5135](https://github.com/wasm-bindgen/wasm-bindgen/pull/5135)

## [0.2.119](https://github.com/rustwasm/wasm-bindgen/compare/0.2.118...0.2.119)

### Added

* Added support for the `wasm64-unknown-unknown` target (memory64 / wasm64).
  `usize` / `isize` and raw pointers are now lowered through an `f64` JS
  number ABI on wasm64 (matching the existing convention used for `Option<u32>`
  etc. on wasm32), with the CLI inspecting the module's memory type to pick
  the right codegen path. Includes a dedicated `wasm64` CI job and test
  suite covering the new ABI paths.
  [#5004](https://github.com/wasm-bindgen/wasm-bindgen/pull/5004)

* Promise ergonomics: `Promise::all_tuple` and `Promise::all_settled_tuple`
  for heterogeneous concurrent awaits (arity 1..=8, destructure via
  `.into_tuple()`), and a new `wasm_bindgen::IntoJsGeneric` trait underpinning
  typed-`Array` inference (with codegen-emitted identity impls and a
  `#[wasm_bindgen(no_into_js_generic)]` opt-out for types like `JsClosure`).
  Also re-exports `JsGeneric` from the prelude. Typed collection on
  `js_sys::Array<T>` is exposed as the inherent constructor
  `Array::<T>::from_iter_typed` (and companion `extend_typed`), inferring `T`
  from the iterator item via `IntoJsGeneric`. The stable `FromIterator` /
  `Extend` impls on `Array` (= `Array<JsValue>`) bound by `AsRef<JsValue>`
  are preserved, so existing `.collect::<Array>()` call sites keep compiling
  unchanged. Fixes [#5042](https://github.com/wasm-bindgen/wasm-bindgen/issues/5042).
  [#5121](https://github.com/wasm-bindgen/wasm-bindgen/pull/5121),
  [#5125](https://github.com/wasm-bindgen/wasm-bindgen/pull/5125)

* Added `wasm_bindgen::instance()` to return the current
  `WebAssembly.Instance`. The generated JS glue retains the
  instantiated `WebAssembly.Instance`.
  [#5118](https://github.com/wasm-bindgen/wasm-bindgen/pull/5118)

* Added a `--cfg=wasm_bindgen_use_js_sys` opt-in that makes async macro codegen
  use `js_sys::futures` instead of `wasm_bindgen_futures`, dropping the need
  for `wasm-bindgen-futures` when the crate already depends on `js-sys`. A cfg
  is used rather than a Cargo feature so the choice stays scoped to the crate
  that opts in.
  [#5112](https://github.com/wasm-bindgen/wasm-bindgen/pull/5112)
  [#5127](https://github.com/wasm-bindgen/wasm-bindgen/pull/5127)

### Changed

* `#[wasm_bindgen]` exports now enforce unwind-safety at compile time under
  `panic = "unwind"`. The generated wrapper for every `&self` / `&mut self`
  method asserts `Self: RefUnwindSafe`, and reference arguments `&T` / `&mut T`
  assert `T: RefUnwindSafe`, before the body runs inside `catch_unwind`. This
  catches at compile time methods whose interior-mutable state could be
  silently torn by a caught panic (e.g. a `RefCell` left borrowed, a `Cell`
  updated halfway through restoring an invariant). The check is a no-op
  outside `panic = "unwind"` builds. Users whose type is genuinely safe can
  opt in with `impl RefUnwindSafe for MyType {}` or by wrapping interior-
  mutable fields in `std::panic::AssertUnwindSafe`.

* Simplified generated `web-sys` bindings by omitting redundant
  `#[wasm_bindgen]` attributes when they match wasm-bindgen defaults, including
  structural method annotations and matching `js_name` entries. The
  `#[wasm_bindgen]` attribute parser now also accepts string-literal forms for
  `extends`, `static_method_of`, and `vendor_prefix` (alongside the existing
  bare-path/ident syntax), and the generator emits these arguments along with
  `js_name` as string literals so `rustfmt` can format the generated
  `#[wasm_bindgen(...)]` attributes uniformly.
  [#5122](https://github.com/wasm-bindgen/wasm-bindgen/pull/5122)

### Fixed

* Fixed namespaced export identifiers in generated JS/TS to use qualified names
  consistently, resolving order-dependent codegen issues across platforms. Also
  fixed `Vec<T>` types in TS signatures to resolve through the identifier map.
  [#5106](https://github.com/wasm-bindgen/wasm-bindgen/pull/5106)

* Fixed `wasm-bindgen-test-runner` treating ChromeDriver stderr warnings as
  startup failures on macOS, causing a restart loop until timeout. The runner
  no longer uses stderr output to determine if a driver has failed; instead a
  per-attempt timeout detects stuck drivers and retries on a new port.
  [#5111](https://github.com/wasm-bindgen/wasm-bindgen/pull/5111)

## [0.2.118](https://github.com/rustwasm/wasm-bindgen/compare/0.2.117...0.2.118)

### Added

* Added `Error::stack_trace_limit()` and `Error::set_stack_trace_limit()` bindings
  to `js-sys` for the non-standard V8 `Error.stackTraceLimit` property.
  [#5082](https://github.com/wasm-bindgen/wasm-bindgen/pull/5082)

* Added support for multiple `#[wasm_bindgen(start)]` functions, which are
  chained together at initialization, as well as a new
  `#[wasm_bindgen(start, private)]` to register a start function without
  exporting it as a public export.
  [#5081](https://github.com/wasm-bindgen/wasm-bindgen/pull/5081)

* Reinitialization is no longer automatically applied when using `panic=unwind`
  and `--experimental-reset-state-function`, instead it is triggered by any
  use of the `handler::schedule_reinit()` function under `panic=unwind`,
  which is supported from within the `on_abort` handler for reinit workflows.
  Renamed `handler::reinit()` to `handler::schedule_reinit()` and removed
  the `set_on_reinit()` handler. The `__instance_terminated` address
  is now always a simple boolean (`0` = live, `1` = terminated).
  [#5083](https://github.com/wasm-bindgen/wasm-bindgen/pull/5083)

* `handler::schedule_reinit()` now works under `panic=abort` builds. Previously
  it was a no-op; it now sets the JS-side reinit flag and the next export call
  transparently creates a fresh `WebAssembly.Instance`.
  [#5099](https://github.com/wasm-bindgen/wasm-bindgen/pull/5099)

### Changed

* MSRV bump from 1.71 to 1.76 for the CLI, and 1.82 to 1.86 for the API
  [#5102](https://github.com/wasm-bindgen/wasm-bindgen/pull/5102)

### Fixed

* ES module `import` statements are now hoisted to the top of generated JS
  files, placed right after the `@ts-self-types` directive. This ensures
  valid ES module output since `import` declarations must precede other
  statements.
  [#5103](https://github.com/wasm-bindgen/wasm-bindgen/pull/5103)

* Fixed two CLI issues affecting WASM modules built by rustc 1.94+. First,
  a panic (`failed to find N in function table`) caused by lld emitting element
  segment offsets as `global.get $__table_base` or extended const expressions
  instead of plain `i32.const N` for large function tables; the fix adds a
  const-expression evaluator in `get_function_table_entry` and guards against
  integer underflow in multi-segment tables. Second, the descriptor interpreter
  now routes all global reads/writes through a single `globals` HashMap seeded
  from the module's own globals, and mirrors the module's actual linear memory
  rather than a fixed 32KB buffer, so the stack pointer's real value is valid
  without any override. This fixes panics like `failed to find 32752 in function
  table` caused by `GOT.func.internal.*` globals being misidentified as the
  stack pointer.
  [#5076](https://github.com/wasm-bindgen/wasm-bindgen/issues/5076)
  [#5080](https://github.com/wasm-bindgen/wasm-bindgen/issues/5080)
  [#5093](https://github.com/wasm-bindgen/wasm-bindgen/issues/5093)
  [#5095](https://github.com/wasm-bindgen/wasm-bindgen/pull/5095)

## [0.2.117](https://github.com/rustwasm/wasm-bindgen/compare/0.2.116...0.2.117)

### Fixed

* Fixed a regression introduced in #5026 where stable `web-sys` methods that
  accept a union type containing a `[WbgGeneric]` interface (e.g.
  `ImageBitmapSource`, which includes `VideoFrame`) incorrectly applied typed
  generics to all union expansions rather than only those whose argument type
  is itself `[WbgGeneric]`. In practice this caused `Window::create_image_bitmap_with_*`
  and the corresponding `WorkerGlobalScope` overloads to return
  `Promise<ImageBitmap>` instead of `Promise<JsValue>` for the stable
  (non-`VideoFrame`) call sites, breaking `JsFuture::from(promise).await?`.
  [#5064](https://github.com/wasm-bindgen/wasm-bindgen/issues/5064)
  [#5073](https://github.com/wasm-bindgen/wasm-bindgen/pull/5073)

* Fixed handling logic for environment variable `WASM_BINDGEN_TEST_ADDRESS` in
  the test runner, when running tests in headless mode.
  [#5087](https://github.com/wasm-bindgen/wasm-bindgen/pull/5087)

## [0.2.116](https://github.com/rustwasm/wasm-bindgen/compare/0.2.115...0.2.116)

### Added

* Added `js_sys::Float16Array` bindings, `DataView` float16 accessors using
  `f32`, and raw `[u16]` helper APIs for interoperability with binary16
  representations such as `half::f16`.
  [#5033](https://github.com/wasm-bindgen/wasm-bindgen/pull/5033)

### Changed

* Updated to Walrus 0.26.1 for deterministic type section ordering.
  [#5069](https://github.com/wasm-bindgen/wasm-bindgen/pull/5069)

* The `#[wasm_bindgen]` macro now emits `&mut (impl FnMut(...) + MaybeUnwindSafe)`
  / `&(impl Fn(...) + MaybeUnwindSafe)` for raw `&mut dyn FnMut` / `&dyn Fn`
  import arguments instead of a hidden generic parameter and where-clause. The
  generated signature is cleaner and the `MaybeUnwindSafe` bound is visible
  directly in the argument position. The ABI and wire format are unchanged.
  When building with `panic=unwind`, closures that capture non-`UnwindSafe`
  values (e.g. `&mut T`, `Cell<T>`) must wrap them in `AssertUnwindSafe` before
  capture; on all other targets `MaybeUnwindSafe` is a no-op blanket impl.
  [#5056](https://github.com/wasm-bindgen/wasm-bindgen/pull/5056)

## [0.2.115](https://github.com/rustwasm/wasm-bindgen/compare/0.2.114...0.2.115)

### Added

* `console.debug/log/info/warn/error` output from user-spawned `Worker` and
  `SharedWorker` instances is now forwarded to the CLI test runner during
  headless browser tests, just like output from the main thread. Works for
  blob URL workers, module workers, URL-based workers (importScripts), nested
  workers, and shared workers (including logs emitted before the first port
  connection). Non-cloneable arguments are serialized via `String()` rather
  than crashing the worker. The `--nocapture` flag is respected.
  [#5037](https://github.com/wasm-bindgen/wasm-bindgen/pull/5037)

* `js_sys::Promise<T>` now implements `IntoFuture`, enabling direct `.await` on
  any JS promise without a wrapper type. The `wasm-bindgen-futures` implementation
  has been moved into `js-sys` behind an optional `futures` feature, which is
  activated automatically when `wasm-bindgen-futures` is a dependency. All
  existing `wasm_bindgen_futures::*` import paths continue to work unchanged via
  re-exports. `js_sys::futures` is also available directly for users who want
  `promise.await` without depending on `wasm-bindgen-futures`.
  [#5049](https://github.com/wasm-bindgen/wasm-bindgen/pull/5049)

* Added `--target emscripten` support, generating a `library_bindgen.js` file
  for consumption by Emscripten at link time. Includes support for futures,
  JS closures, and TypeScript output. A new Emscripten-specific test runner is
  also included, along with CI integration.
  [#4443](https://github.com/wasm-bindgen/wasm-bindgen/pull/4443)

* Added `VideoFrame`, `VideoColorSpace`, and related WebCodecs dictionaries/enums to `web-sys`.
  [#5008](https://github.com/wasm-bindgen/wasm-bindgen/pull/5008)

* Added `wasm_bindgen::handler` module with `set_on_abort` and `set_on_reinit`
  hooks for `panic=unwind` builds. `set_on_abort` registers a callback invoked
  after the instance is terminated (hard abort, OOM, stack overflow).
  `set_on_reinit` registers a callback invoked after `reinit()` resets the
  WebAssembly instance via `--experimental-reset-state-function`. Handlers are
  stored as Wasm indirect-function-table indices so dispatch is safe even when
  linear memory is corrupt.

### Changed

* Replaced per-closure generic destructors with a single `__wbindgen_destroy_closure`
  export.
  [#5019](https://github.com/wasm-bindgen/wasm-bindgen/pull/5019)

* Refactored the headless browser test runner logging pipeline for dramatically improved
  performance (>400x faster on Chrome, >10x on Firefox, ~5x on Safari). Switched to
  incremental DOM scraping with `textContent.slice(offset)`, append-only output semantics,
  unified log capture across all log levels on failure, and browser-specific invisible-div
  optimizations (`display:none` for Chrome/Firefox, `visibility:hidden` for Safari).
  [#4960](https://github.com/wasm-bindgen/wasm-bindgen/pull/4960)

* TTY-gated status/clear output in the test runner shell to avoid `\r` control-character
  artifacts in non-interactive (CI) environments.
  [#4960](https://github.com/wasm-bindgen/wasm-bindgen/pull/4960)

* Added `bench_console_log_10mb` benchmark alongside the existing 1MB benchmark for the
  headless test runner. The main branch cannot complete this benchmark at any volume.
  [#4960](https://github.com/wasm-bindgen/wasm-bindgen/pull/4960)

* Updated to Walrus 0.26
  [#5057](https://github.com/wasm-bindgen/walrus/pull/5057)

### Fixed

* Fixed argument order when calling multi-parameter functions in the
  `wasm-bindgen` interpreter by reversing the args collected from the stack.
  [#5047](https://github.com/wasm-bindgen/wasm-bindgen/pull/5047)

* Added support for per-operation `[WbgGeneric]` in WebIDL, restoring typed
  generic return types (e.g. `Promise<ImageBitmap>`) for `createImageBitmap` on
  `Window` and `WorkerGlobalScope` that were lost after the `VideoFrame`
  stabilization.
  [#5026](https://github.com/wasm-bindgen/wasm-bindgen/pull/5026)

* Fixed missing `#[cfg(feature = "...")]` gates on deprecated dictionary builder
  methods and getters for union-typed fields (e.g. `{Open,Save,Directory}FilePickerOptions::start_in()`),
  and fixed per-setter doc requirements to list each setter's own required features.
  [#5039](https://github.com/wasm-bindgen/wasm-bindgen/pull/5039)

* Fixed `JsOption::new()` to use `undefined` instead of `null`, to be compatible with `Option::None` and JS default parameters.
  [#5023](https://github.com/wasm-bindgen/wasm-bindgen/pull/5023)

* Fixed unsound `unsafe` transmutes in `JsOption<T>::wrap`, `as_option`, and `into_option`
  by replacing `transmute_copy` with `unchecked_into()`. Also tightened the `JsGeneric`
  trait bound and `JsOption<T>` impl block to require `T: JsGeneric` (which implies `JsCast`),
  preventing use with arbitrary non-JS types.
  [#5030](https://github.com/wasm-bindgen/wasm-bindgen/pull/5030)

* Fixed headless test runner emitting `\r` carriage-return sequences in non-TTY environments,
  which polluted captured logs in CI and complicated output-matching tests.
  [#4960](https://github.com/wasm-bindgen/wasm-bindgen/pull/4960)

* Fixed headless test runner printing incomplete and out-of-order log output on test failures
  by merging all five log levels into a single unified output div.
  [#4960](https://github.com/wasm-bindgen/wasm-bindgen/pull/4960)

* Fixed large test outputs (10MB+) causing oversized WebDriver responses that were either
  extremely slow or crashed completely, by switching to incremental streaming output collection.
  [#4960](https://github.com/wasm-bindgen/wasm-bindgen/pull/4960)

* Fixed a duplciate wasm export in node ESM atomics, when compiled in debug mode
  [#5028](https://github.com/wasm-bindgen/wasm-bindgen/pull/5028)

* Fixed a type inference regression (`E0283: type annotations needed`) introduced
  in v0.2.109 where the stable `FromIterator` and `Extend` impls on `js_sys::Array`
  were changed from `A: AsRef<JsValue>` to `A: AsRef<T>`. Because `#[wasm_bindgen]`
  generates multiple `AsRef` impls per type, the compiler could not uniquely resolve
  `T`, breaking code like `Array::from_iter([my_wasm_value])` without explicit
  annotations. The stable impls are restored to `A: AsRef<JsValue>` (returning
  `Array<JsValue>`); the generic `A: AsRef<T>` forms remain available under
  `js_sys_unstable_apis`.
  [#5052](https://github.com/wasm-bindgen/wasm-bindgen/pull/5052)

* Fixed `skip_typescript` not being respected when using `reexport`, causing
  TypeScript definitions to be incorrectly emitted for re-exported items marked
  with `#[wasm_bindgen(skip_typescript)]`.
  [#5051](https://github.com/wasm-bindgen/wasm-bindgen/pull/5051)

### Removed

## [0.2.114](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.113...0.2.114)

### Added

* Added `[WbgGeneric]` WebIDL extended attribute for opting stable dictionary and interface
  definitions into typed generics (the same signatures unstable APIs use), avoiding legacy
  `&JsValue` fallbacks. Applied to all new VideoFrame-related types.
  [#5008](https://github.com/wasm-bindgen/wasm-bindgen/pull/5008)

* Added `unchecked_optional_param_type` attribute for marking exported function parameters as
  optional in TypeScript (`?:`) and JSDoc (`[paramName]`) output. Mutually exclusive with
  `unchecked_param_type`. Required parameters after optional parameters are rejected at compile time.
  [#5002](https://github.com/wasm-bindgen/wasm-bindgen/pull/5002)

* Added termination detection for `panic=unwind` builds. When a non-JS exception (e.g. a Rust
  panic) escapes from Wasm, the instance is marked as terminated and subsequent calls from JS
  into Wasm will throw a `Module terminated` error instead of re-entering corrupted state.
  [#5005](https://github.com/wasm-bindgen/wasm-bindgen/pull/5005)

* When `--reset-state` is combined with `panic=unwind` builds, the Wasm instance is
  automatically reset after a fatal termination, allowing subsequent calls to succeed
  instead of throwing a `Module terminated` error.
  [#5013](https://github.com/wasm-bindgen/wasm-bindgen/pull/5013)

### Changed

* Replaced runtime `0x80000000` vtable bit-flag for closure unwind safety with a
  compile-time `const UNWIND_SAFE: bool` generic on the invoke shim, `OwnedClosure`,
  and `BorrowedClosure`. Removes `OwnedClosureUnwind` and deduplicates internal
  closure helpers. The public API is unchanged.
  [#5003](https://github.com/wasm-bindgen/wasm-bindgen/pull/5003)

* Removed unused `IntoWasmClosureRef*::WithLifetime` types,
  `WasmClosure::to_wasm_slice`, and a lifetime from
  `IntoWasmClosureRef*`; moved `Static` associated type into `WasmClosure`.
  [#5003](https://github.com/wasm-bindgen/wasm-bindgen/pull/5003)

### Fixed

* Fixed exported structs/enums/functions with the same `js_name` but different
  `js_namespace` values producing symbol collisions at compile time, by deriving
  internal wasm symbols from a qualified name that includes the namespace.
  [#4977](https://github.com/wasm-bindgen/wasm-bindgen/pull/4977)

* Fixed soundness hole in `ScopedClosure`'s `UpcastFrom` that allowed to extend the lifetime after the original `ScopedClosure` was dropped.
  [#5006](https://github.com/wasm-bindgen/wasm-bindgen/pull/5006)

## [0.2.113](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.112...0.2.113)

### Changed

* Reduced usage of `unsafe` code: replaced `transmute`/`transmute_copy` with safe
  alternatives for `Boolean`/`Null`/`Undefined` constants and `ArrayTuple` conversions,
  unified duplicated `AsRef`/`From` impls for generic imported types, and removed the
  `__wbindgen_object_is_undefined` intrinsic in favor of a safe Rust-side equivalent.
  [#4993](https://github.com/wasm-bindgen/wasm-bindgen/pull/4993)

* Renamed `__wbindgen_object_is_null_or_undefined` intrinsic to
  `__wbindgen_is_null_or_undefined` and removed the `__wbindgen_object_is_undefined`
  intrinsic, replacing it with a safe Rust-side check. The `is_null_or_undefined` check
  now uses safe `&JsValue` ABI instead of raw `u32`.
  [#4994](https://github.com/wasm-bindgen/wasm-bindgen/pull/4994)
### Fixed

* Fixed incorrect method naming for stable web-sys methods that reference unstable
  types (e.g. `texImage2D` taking a `VideoFrame` parameter). These methods were
  being named in a separate unstable expansion namespace, producing overly-short
  names like `tex_image_2d` instead of the correct
  `tex_image_2d_with_u32_and_u32_and_video_frame`. The fix separates the signature
  classification to distinguish "from unstable IDL" (authoritative overrides) from
  "stable method using an unstable type", ensuring the latter is named as part of
  the stable expansion.
  [#4991](https://github.com/wasm-bindgen/wasm-bindgen/pull/4991)

## [0.2.112](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.111...0.2.112)

### Removed

* Removed `ImmediateClosure` type introduced in 0.2.109. Stack-borrowed `&dyn Fn` / `&mut dyn FnMut`
  closures are now treated as unwind safe by default (panics are caught and converted to JS exceptions
  with proper unwinding). A unified `ScopedClosure::immediate` approach may be revisited in a future
  release.
  [#4986](https://github.com/wasm-bindgen/wasm-bindgen/pull/4986)

## [0.2.111](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.110...0.2.111)

### Fixed

* Restored backwards compatibility for breaking changes introduced in 0.2.110:
  re-added deprecated `Promise::then2` binding, reverted `Promise::all_settled`
  stable signature to take `&JsValue` instead of owned `Object`, and added
  default type parameters (`= JsValue`) to `ArrayIntoIter`, `ArrayIter`, and
  `Iter` structs.
  [#4979](https://github.com/wasm-bindgen/wasm-bindgen/pull/4979)

## [0.2.110](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.109...0.2.110)

### Changed

* Refactor new closure methods - ensures that all closure constructor functions have the variants `Closure::foo()`, `Closure::foo_aborting()` and
  `Closure::foo_assert_unwind_safe()` this then fully allows switching from the UnwindSafe bound now being applies on foo() to use one of the
  alternatives, given these limitations of AssertUnwindSafe. The same applies to `ImmediateClosure`. In addition, mutable reentrancy guards are
  added for `ImmediateClosure`, and it is updated to be pass-by-value as well.
  [#4975](https://github.com/wasm-bindgen/wasm-bindgen/pull/4975)

### Fixed

* Fixed a regression where Array.of1,... variants using generic `Array<T>` broke inference.
  Reverted to use non-generic JsValue arguments. In addition extends generic class hoisting to
  for constructors to also include `static_method_of` methods returning the own type, to allow
  `Array::of` generic to now be on the `Array<T>` impl block.
  [#4974](https://github.com/wasm-bindgen/wasm-bindgen/pull/4974)

## [0.2.109](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.108...0.2.109)

### Added

* Added support for erasable generic type parameters on imported JavaScript types,
  using sound type erasure in JS bindgen boundary. Includes updated js-sys bindings
  with generic implementations for many standard JS types and functions including
  `Array<T>`, `Promise<T>`, `Map<K, V>`, `Iterator<T>`, and more.
  [#4876](https://github.com/wasm-bindgen/wasm-bindgen/pull/4876)

* Added `ScopedClosure<'a, T>` as a unified closure type with lifetime parameter. `ScopedClosure::borrow(&f)` (for immutable `Fn`) and `ScopedClosure::borrow_mut(&mut f)` (for mutable `FnMut`) create borrowed closures that can capture non-`'static` references, ideal for immediate/synchronous JS callbacks. `Closure<T>` is now a type alias for `ScopedClosure<'static, T>`, maintaining backwards compatibility. Also added `IntoWasmAbi` implementation for `Closure<T>` enabling pass-by-value ownership transfer to JavaScript.

* Added `ImmediateClosure<'a, T>` as a lightweight, unwind-safe replacement for
  `&dyn FnMut` in immediate/synchronous callbacks. Unlike `ScopedClosure`, it has
  no JS call on creation, no JS call on drop, and no GC overhead—the same ABI as
  `&dyn FnMut` but with panic safety. Use `ImmediateClosure::new(&f)` for
  immutable `Fn` closures (easier to satisfy unwind safety) or `ImmediateClosure::new_mut(&mut f)` for
  mutable `FnMut` closures. Closure parameter types are automatically inferred from context.
  Also implements `From<&ImmediateClosure<T>> for ScopedClosure<T>` for API migration.
  [#4950](https://github.com/wasm-bindgen/wasm-bindgen/issues/4950)

* Implement `#[wasm_bindgen(catch)]` exception handling directly in Wasm using
  `WebAssembly.JSTag` when Wasm exception handling is available. This generates
  smaller and faster code by avoiding JavaScript `handleError` wrapper functions.
  [#4942](https://github.com/wasm-bindgen/wasm-bindgen/pull/4942)

* Add Node.js `worker_threads` support for atomics builds. When targeting Node.js with atomics enabled, wasm-bindgen now generates `initSync({ module, memory, thread_stack_size })` and `__wbg_get_imports(memory)` functions that allow worker threads to initialize with a shared WebAssembly.Memory and pre-compiled module. Auto-initialization occurs only on the main thread for backwards compatibility.

* Added a panic message when a getter has more than one argument.
  [#4936](https://github.com/wasm-bindgen/wasm-bindgen/pull/4936)

* Added support for WebIDL namespace attributes in `wasm-bindgen-webidl`. This enables
  APIs like the CSS Custom Highlight API which adds the `highlights` attribute to the `CSS` namespace.
  [#4930](https://github.com/wasm-bindgen/wasm-bindgen/issues/4930)

* Added stable `ShowPopoverOptions` dictionary and `show_popover_with_options()` method to
  `HtmlElement`, and unstable `TogglePopoverOptions` dictionary per the WHATWG HTML spec.
  [#4968](https://github.com/wasm-bindgen/wasm-bindgen/pull/4968)

* Added unstable Geolocation API types per the latest W3C spec: `GeolocationCoordinates`,
  `GeolocationPosition`, and `GeolocationPositionError`. The `Geolocation` interface now
  has both stable methods (using the old `Position`/`PositionError` types with `[Throws]`)
  and unstable methods (using the new types without `[Throws]}`, matching actual browser behavior).
  [#2578](https://github.com/AbesBend662/AbesBend662.github.io/pull/2578)

* Added `matrixTransform()` method to `DOMPointReadOnly` in `web-sys`.
  [#4962](https://github.com/wasm-bindgen/wasm-bindgen/pull/4962)

* Added the `web` and `node` targets to the `--experimental-reset-state-function` flag.
  [#4909](https://github.com/wasm-bindgen/wasm-bindgen/pull/4909)

* Added `oncancel` event handler to `GlobalEventHandlers` (available on `HtmlElement`,
  `Document`, `Window`, etc.).
  [#4542](https://github.com/wasm-bindgen/wasm-bindgen/pull/4542)

* Added `CommandEvent` and `CommandEventInit` from the Invoker Commands API.
  [#4552](https://github.com/wasm-bindgen/wasm-bindgen/pull/4552)

* Added `AbstractRange`, `StaticRange`, and `StaticRangeInit` interfaces.
  [#4221](https://github.com/wasm-bindgen/wasm-bindgen/pull/4221)

* Updated WebCodecs API to Working Draft 2026-01-29 and MediaRecorder API to 2025-04-17.
  Added `rotation` and `flip` to `VideoDecoderConfig`.
  [#4411](https://github.com/wasm-bindgen/wasm-bindgen/pull/4411)

* Added support for unstable WebIDL to override stable attribute types, allowing
  corrected type signatures behind `web_sys_unstable_apis`. Applied to `MouseEvent`
  coordinate attributes (`clientX`, `clientY`, `screenX`, `screenY`, `offsetX`,
  `offsetY`, `pageX`, `pageY`) which now return `f64` instead of `i32` when
  unstable APIs are enabled, per the CSSOM View spec draft.
  [#4935](https://github.com/wasm-bindgen/wasm-bindgen/pull/4935)

* Added support for unstable WebIDL to override stable method return types. This
  enables User Timing Level 3 APIs where `Performance.mark()` and `Performance.measure()`
  return `PerformanceMark` and `PerformanceMeasure` respectively (instead of `undefined`)
  when `web_sys_unstable_apis` is enabled. Also added `PerformanceMarkOptions`,
  `PerformanceMeasureOptions`, and the `detail` attribute on marks/measures.
  [#3734](https://github.com/wasm-bindgen/wasm-bindgen/pull/3734)

* Added non-standard `mode` option for `FileSystemFileHandle.createSyncAccessHandle()`.
  Also improved WebIDL generator to track stability at the signature level, allowing
  stable methods to have unstable overloads.
  [#4928](https://github.com/wasm-bindgen/wasm-bindgen/issues/4928)

* Updated WebGPU bindings to the February 2026 spec. Dictionary fields with union
  types now generate multiple type-safe setters (e.g. `set_resource_gpu_sampler()`,
  `set_resource_gpu_texture_view()`) alongside a deprecated fallback setter. Sequence
  arguments in unstable APIs now use typed slices (`&[T]`) instead of `&JsValue`.
  Fixed inner string enum types to use `JsString` in generic positions, added `BigInt`
  to builtin identifiers, and fixed dictionary field feature gates to not over-constrain
  getters with setter type requirements.
  [#4955](https://github.com/wasm-bindgen/wasm-bindgen/pull/4955)

* Improved dictionary union type expansion: stable fallback setters are no longer
  deprecated, and unstable builder methods now use the first typed variant instead
  of `&JsValue`. Dictionaries with required union fields now generate expanded
  constructors for each variant (e.g. `new()`, `new_with_gpu_texture_view()`),
  with duplicate-signature variants elided.
  [#4966](https://github.com/wasm-bindgen/wasm-bindgen/pull/4966)

### Changed

* Increased externref stack size from 128 to 1024 slots to prevent "table index is out of bounds"
  errors in applications with deep call stacks or many concurrent async operations.
  [#4951](https://github.com/wasm-bindgen/wasm-bindgen/pull/4951)

* `Closure::new()`, `Closure::once()`, and related methods now require `UnwindSafe` bounds on closures when building with `panic=unwind`. New `_aborting` variants (`new_aborting()`, `once_aborting()`, etc.) are provided for closures that don't need panic catching and want to avoid the `UnwindSafe` requirement.
  [#4893](https://github.com/wasm-bindgen/wasm-bindgen/pull/4893)

* `global` does not use the unsafe-eval `new Function` trick anymore allowing to have CSP strict compliant packages with `wasm-bindgen`.
  [#4910](https://github.com/wasm-bindgen/wasm-bindgen/pull/4910)

* `eval` and `Function` constructors are now gated behind the `unsafe-eval` feature.
  [#4914](https://github.com/wasm-bindgen/wasm-bindgen/pull/4914)

### Fixed

* Fixed incorrect JS export names when LLVM merges identical functions at `opt-level >= 2`.
  [#4946](https://github.com/wasm-bindgen/wasm-bindgen/issues/4946)

* Fixed incorrect `Closure` adapter deduplication when wasm-ld's Identical Code Folding merges
  invoke functions for different closure types into the same export.
  [#4953](https://github.com/wasm-bindgen/wasm-bindgen/issues/4953)

* Fixed `ReferenceError` when using Rust struct names that conflict with JS builtins (e.g., `Array`).
  The constructor now correctly uses the aliased `FinalizationRegistry` identifier.
  [#4932](https://github.com/wasm-bindgen/wasm-bindgen/pull/4932)

* Fixed `Element::scroll_top()`, `Element::scroll_left()`, and `HtmlElement::scroll_top()`
  to return `f64` instead of `i32` per the CSSOM View spec, behind `web_sys_unstable_apis`.
  The stable API is unchanged for backwards compatibility.
  [#4525](https://github.com/wasm-bindgen/wasm-bindgen/issues/4525)

* Added spec-compliant `i32` parameter types for `CanvasRenderingContext2d::get_image_data()`
  and `put_image_data()` (and `OffscreenCanvasRenderingContext2d` equivalents) behind
  `web_sys_unstable_apis`. Per the HTML spec, `getImageData` and `putImageData` use `long`
  (i32) for coordinates, not `double` (f64). The stable API is unchanged for backwards
  compatibility.
  [#1920](https://github.com/wasm-bindgen/wasm-bindgen/pull/1920)

* Fixed incorrect `#[cfg(web_sys_unstable_apis)]` gating on stable method signatures that
  share a WebIDL operation with unstable overloads. For example, `Clipboard.read()` (0 args)
  was incorrectly gated as unstable because the unstable `read(options)` overload existed.
  The WebIDL code generator now uses an authoritative expansion model where stable and unstable
  signature sets are built independently and compared: identical signatures merge (no gate),
  stable-only signatures get `not(unstable)`, and unstable-only signatures get `unstable`.
  Also adds typed generics (`Promise<T>`, `Array<T>`, `Function<fn(...)>`, etc.) to all
  unstable API methods, and adds missing `PhotoCapabilities`, `PhotoSettings`,
  `MediaSettingsRange`, `Point2D`, `RedEyeReduction`, `FillLightMode`, and `MeteringMode`
  types from the W3C Image Capture spec.
  [#4964](https://github.com/wasm-bindgen/wasm-bindgen/pull/4964)

* Fixed `unfulfilled_lint_expectations` warnings when using `#[expect(...)]` attributes
  on functions annotated with `#[wasm_bindgen]`. The `#[expect]` attributes are now
  converted to `#[allow]` in generated code to prevent spurious warnings.
  [#4409](https://github.com/wasm-bindgen/wasm-bindgen/pull/4409)

## [0.2.108](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.107...0.2.108)

### Fixed

* Fixed regression where `panic=unwind` builds for non-Wasm targets would trigger `UnwindSafe` assertions.
  [#4903](https://github.com/wasm-bindgen/wasm-bindgen/pull/4903)

## [0.2.107](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.106...0.2.107)

### Added

* Support catching panics, and raising JS Exceptions for them, when building
  with panic=unwind on nightly, with the `std` feature.
  [#4790](https://github.com/wasm-bindgen/wasm-bindgen/pull/4790)

* Added support for passing `&[JsValue]` slices from Rust to JavaScript functions.
  [#4872](https://github.com/wasm-bindgen/wasm-bindgen/pull/4872)

* Added `private` attribute on exported types to allow generating
  exports and structs as implicit internal exported types for function
  arguments and returns, without exporting them on the public interface.
  [#4788](https://github.com/wasm-bindgen/wasm-bindgen/pull/4788)

* Added `iter_custom` and `iter_custom_future` for bench to do custom measurements.
  [#4841](https://github.com/wasm-bindgen/wasm-bindgen/pull/4841)

* Added [Window Management API](https://w3c.github.io/window-management/).
  [#4843](https://github.com/wasm-bindgen/wasm-bindgen/pull/4843)

### Changed

* Changed WASM import namespace from `wbg` to `./{name}_bg.js` for `web` and `no-modules` targets,
  aligning with `bundler` and `experimental-nodejs-module` to enable cross-target WASM sharing.
  [#4850](https://github.com/rustwasm/wasm-bindgen/pull/4850)

* Replace `WASM_BINDGEN_UNSTABLE_TEST_PROFRAW_OUT` and `WASM_BINDGEN_UNSTABLE_TEST_PROFRAW_PREFIX` with parsing `LLVM_PROFILE_FILE` analogous to Rust test coverage.
  [#4367](https://github.com/wasm-bindgen/wasm-bindgen/pull/4367)

* Typescript custom sections sorted alphabetically across codegen-units.
  [#4738](https://github.com/wasm-bindgen/wasm-bindgen/pull/4738)

* Optimized demangling performance by removing redundant string formatting
  [#4867](https://github.com/wasm-bindgen/wasm-bindgen/pull/4867)

* Changed WASM import namespace from `__wbindgen_placeholder__` to `./{name}_bg.js` for `node` targets, aligning with `bundler` and `experimental-nodejs-module` to enable cross-target WASM sharing.
  [#4869](https://github.com/rustwasm/wasm-bindgen/pull/4869)

* Changed WASM import namespace from `__wbindgen_placeholder__` to `./{name}_bg.js` for `deno` and `module` targets, aligning with `node`, `bundler` and `experimental-nodejs-module` to enable cross-target WASM sharing.
  [#4871](https://github.com/rustwasm/wasm-bindgen/pull/4871)

* Consolidate JavaScript glue generation
  Move target-specific JS emission into a single finalize phase, reducing
  branching and making the generated output more consistent across targets.
  - Centralize JS output assembly in a single finalize phase (exports/imports/wasm loading).
  - Make `--target experimental-nodejs-module` emit one JS entrypoint (no separate `_bg.js`).
  - Ensure Node (CJS/ESM) and bundler entrypoints only expose public exports (no internal import shims).
  - Add `/* @ts-self-types="./<name>.d.ts" */` to JS entrypoints for JSR/Deno resolution.
  - Refresh reference test fixtures.
  [#4879](https://github.com/wasm-bindgen/wasm-bindgen/pull/4879)

* Forward worker errors to test output in the test runner.
  [#4855](https://github.com/wasm-bindgen/wasm-bindgen/pull/4855)

### Fixed

* Fix: Include doc comments in TypeScript definitions for classes
  [#4858](https://github.com/wasm-bindgen/wasm-bindgen/pull/4858)

* Interpreter: support try_table blocks
  [#4862](https://github.com/wasm-bindgen/wasm-bindgen/pull/4862)

* Interpreter: Stop interpretting descriptor after `__wbindgen_describe_cast`
  [#4862](https://github.com/wasm-bindgen/wasm-bindgen/pull/4898)

## [0.2.106](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.105...0.2.106)

### Added

* New MSRV policy, and bump of the MSRV fo 1.71.
  [#4801](https://github.com/wasm-bindgen/wasm-bindgen/pull4801)

* Added `CSS Custom Highlight` API to `web-sys`.
  [#4792](https://github.com/wasm-bindgen/wasm-bindgen/pull/4792)

* Added typed `this` support in the first argument in free function exports via
  a new `#[wasm_bindgen(this)]` attribute.
  [#4757](https://github.com/wasm-bindgen/wasm-bindgen/pull/4757)

* Added `reexport` attribute for imports to support re-exporting imported types,
  with optional renaming.
  [#4759](https://github.com/wasm-bindgen/wasm-bindgen/pull/4759)

* Added `js_namespace` attribute on exported types, mirroring the import
  semantics to enable arbitrarily nested exported interface objects.
  [#4744](https://github.com/wasm-bindgen/wasm-bindgen/pull/4744)

* Added 'container' attribute to `ScrollIntoViewOptions`
  [#4806](https://github.com/wasm-bindgen/wasm-bindgen/pull/4806)

* Updated and refactored output generation to use alphabetical ordering
  of declarations.
  [#4813](https://github.com/wasm-bindgen/wasm-bindgen/pull/4813)

* Added benchmark support to `wasm-bindgen-test`.
  [#4812](https://github.com/wasm-bindgen/wasm-bindgen/pull/4812)
  [#4823](https://github.com/wasm-bindgen/wasm-bindgen/pull/4823)

### Fixed

* Fixed node test harness getting stuck after tests completed.
  [#4776](https://github.com/wasm-bindgen/wasm-bindgen/pull/4776)

* Quote names containing colons in generated .d.ts.
  [#4488](https://github.com/wasm-bindgen/wasm-bindgen/pull/4488)

* Fixes TryFromJsValue for structs JsValue stack corruption on failure.
  [#4786](https://github.com/wasm-bindgen/wasm-bindgen/pull/4786)

* Fixed `wasm-bindgen-test-runner` outputting empty line when using the `--list` option. In particular, `cargo-nextest` now works correctly.
  [#4803](https://github.com/wasm-bindgen/wasm-bindgen/pull/4803)

* It now works to build with `-Cpanic=unwind`.
  [#4796](https://github.com/wasm-bindgen/wasm-bindgen/pull/4796)
  [#4783](https://github.com/wasm-bindgen/wasm-bindgen/pull/4783)
  [#4782](https://github.com/wasm-bindgen/wasm-bindgen/pull/4782)

* Fixed duplicate symbols caused by enabling v0 mangling.
  [#4822](https://github.com/wasm-bindgen/wasm-bindgen/pull/4822)

* Fixed a multithreaded wasm32+atomics race where `Atomics.waitAsync` promise callbacks could call `run` without waking first, causing sporadic panics.
  [#4821](https://github.com/wasm-bindgen/wasm-bindgen/pull/4821)

### Removed

## [0.2.105](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.104...0.2.105)

### Added

* Added `Math::PI` binding to `js_sys`, exposing the ECMAScript `Math.PI` constant.
  [#4748](https://github.com/wasm-bindgen/wasm-bindgen/pull/4748)

* Added ability to use `--keep-lld-exports` in `wasm-bindgen-test-runner` by setting the `WASM_BINDGEN_KEEP_LLD_EXPORTS` environment variable.
  [#4736](https://github.com/wasm-bindgen/wasm-bindgen/pull/4736)

* Added `CookieStore` API.
  [#4706](https://github.com/wasm-bindgen/wasm-bindgen/pull/4706)

* Added `run_cli_with_args` library functions to all `wasm_bindgen_cli` entrypoints.
  [#4710](https://github.com/wasm-bindgen/wasm-bindgen/pull/4710)

* Added `get_raw` and `set_raw` for `WebAssembly.Table`.
  [#4701](https://github.com/wasm-bindgen/wasm-bindgen/pull/4701)

* Added `new_with_value` and `grow_with_value` for `WebAssembly.Table`.
  [#4698](https://github.com/wasm-bindgen/wasm-bindgen/pull/4698)

* Added better support for async stack traces when building in debug mode.
  [#4711](https://github.com/wasm-bindgen/wasm-bindgen/pull/4711)

* Extended support for `TryFromJsValue` trait implementations.
  [#4714](https://github.com/wasm-bindgen/wasm-bindgen/pull/4714)

* New `JsValue.is_null_or_undefined()` method and intrinsic.
  [#4751](https://github.com/wasm-bindgen/wasm-bindgen/pull/4751)

* Support for `Option<JsValue>` in function arguments and return.
  [#4752](https://github.com/wasm-bindgen/wasm-bindgen/pull/4752)

* Support for `WASM_BINDGEN_KEEP_TEST_BUILD=1` environment variable
  to retain build files when using the test runner.
  [#4758](https://github.com/wasm-bindgen/wasm-bindgen/pull/4758)

### Fixed

* Fixed multithreading JS output for targets `bundler`, `deno` and `module`.
  [#4685](https://github.com/wasm-bindgen/wasm-bindgen/pull/4685)

* Fixed `TextDe/Encoder` detection for audio worklet use-cases.
  [#4703](https://github.com/wasm-bindgen/wasm-bindgen/pull/4703)

* Fixed post-processing failures in case Std has debug assertions enabled.
  [#4705](https://github.com/wasm-bindgen/wasm-bindgen/pull/4705)

* Fixed JS memory leak in `wasm_bindgen::Closure`.
  [#4709](https://github.dev/wasm-bindgen/wasm-bindgen/pull/4709)

* Fixed warning when using `#[wasm_bindgen(wasm_bindgen=xxx)]` on struct.
  [#4715](https://github.dev/wasm-bindgen/wasm-bindgen/pull/4715)

### Removed

* Internal crate `wasm-bindgen-backend` will no longer be published.
  [#4696](https://github.com/wasm-bindgen/wasm-bindgen/pull/4696)

## [0.2.104](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.103...0.2.104)

### Added

* Added bindings for `WeakRef`.
  [#4659](https://github.com/wasm-bindgen/wasm-bindgen/pull/4659)

* Support `Symbol.dispose` methods by default, when it is supported in the environment.
  [#4666](https://github.com/wasm-bindgen/wasm-bindgen/pull/4666)

* Added `aarch64-unknown-linux-musl` release artifacts.
  [#4668](https://github.com/wasm-bindgen/wasm-bindgen/pull/4668)

### Changed

* Unconditionally use the global `TextEncoder`/`TextDecoder` for string encoding/decoding. The Node.js output now requires a minimum of Node.js v11.
  [#4670](https://github.com/wasm-bindgen/wasm-bindgen/pull/4670)

* Deprecate the `msrv` crate feature. MSRV detection is now always on.
  [#4675](https://github.com/wasm-bindgen/wasm-bindgen/pull/4675)

### Fixed

* Fixed wasm-bindgen-cli's `encode_into` argument not working.
  [#4663](https://github.com/wasm-bindgen/wasm-bindgen/pull/4663)

* Fixed a bug in `--experimental-reset-state-function` support for heap reset.
  [#4665](https://github.com/wasm-bindgen/wasm-bindgen/pull/4665)

* Fixed compilation failures on Rust v1.82 and v1.83.
  [#4675](https://github.com/wasm-bindgen/wasm-bindgen/pull/4675)

--------------------------------------------------------------------------------

## [0.2.103](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.102...0.2.103)

### Fixed

* Fixed incorrect function mapping during post-processing.
  [#4656](https://github.com/wasm-bindgen/wasm-bindgen/pull/4656)

--------------------------------------------------------------------------------

## [0.2.102](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.101...0.2.102)

### Added

* Added `DocumentOrShadowRoot.adoptedStyleSheets`.
  [#4625](https://github.com/wasm-bindgen/wasm-bindgen/pull/4625)

* Added support for arguments with spaces using shell-style quoting in webdriver `*_ARGS`
  environment variables to `wasm-bindgen-test`.
  [#4433](https://github.com/wasm-bindgen/wasm-bindgen/pull/4433)

* Added ability to determine WebDriver JSON config location via
  `WASM_BINDGEN_TEST_WEBDRIVER_JSON` environment variable to
  `wasm-bindgen-test`.
  [#4434](https://github.com/wasm-bindgen/wasm-bindgen/pull/4434)

* Generate DWARF for tests by default. See the [guide on debug information] for more details.
  [#4635](https://github.com/wasm-bindgen/wasm-bindgen/pull/4635)

  [guide on debug information]: https://wasm-bindgen.github.io/wasm-bindgen/reference/debug-info.html

* New `--target=module` target for outputting source phase imports.
  [#4638](https://github.com/wasm-bindgen/wasm-bindgen/pull/4638)

### Changed

* Hidden deprecated options from the `wasm-bindgen --help` docs.
  [#4646](https://github.com/wasm-bindgen/wasm-bindgen/pull/4646)

### Fixed

* Fixed wrong method names for `GestureEvent` bindings.
  [#4615](https://github.com/wasm-bindgen/wasm-bindgen/pull/4615)

* Fix crash caused by allocations during `TypedArray` interactions.
  [#4622](https://github.com/wasm-bindgen/wasm-bindgen/pull/4622)

--------------------------------------------------------------------------------

## [0.2.101](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.100...0.2.101)

### Added

* Added format and colorSpace support to VideoFrameCopyToOptions
  [#4543](https://github.com/wasm-bindgen/wasm-bindgen/pull/4543)

* Added support for the [`onbeforeinput`](https://developer.mozilla.org/en-US/docs/Web/API/Element/beforeinput_event) attribute.
  [#4544](https://github.com/wasm-bindgen/wasm-bindgen/pull/4544)

* `TypedArray::new_from_slice(&[T])` constructor that allows to create a
  JS-owned `TypedArray` from a Rust slice.
  [#4555](https://github.com/wasm-bindgen/wasm-bindgen/pull/4555)

* Added `Function::call4` and `Function::bind4` through `Function::call9` `Function::bind9` methods for calling  and binding JavaScript functions with 4-9 arguments.
  [#4572](https://github.com/wasm-bindgen/wasm-bindgen/pull/4572)

* Added isPointInFill and isPointInStroke methods for the SVGGeometryElement idl.
  [#4509](https://github.com/wasm-bindgen/wasm-bindgen/pull/4509)

* Added unstable bindings for `GestureEvent`.
  [#4589](https://github.com/wasm-bindgen/wasm-bindgen/pull/4589)

* Stricter checks for `module`, `raw_module` and `inline_js` attributes applied to inapplicable items.
  [#4522](https://github.com/wasm-bindgen/wasm-bindgen/pull/4522)

* Add bindings for `PictureInPicture`.
  [#4593](https://github.com/rustwasm/wasm-bindgen/pull/4593)

* Added `bytes` method for the `Blob` idl
  [#4506](https://github.com/wasm-bindgen/wasm-bindgen/pull/4506)

* Add error message when export symbol is not found
  [#4594](https://github.com/wasm-bindgen/wasm-bindgen/pull/4594)

### Changed

* Deprecate async constructors.
  [#4402](https://github.com/rustwasm/wasm-bindgen/pull/4402)

* The `size` argument to `GPUCommandEncoder.copyBufferToBuffer` is now optional.
  [#4508](https://github.com/wasm-bindgen/wasm-bindgen/pull/4508)

* MSRV of CLI tools bumped to v1.82. This does not affect libraries like `wasm-bindgen`, `js-sys` and `web-sys`!
  [#4608](https://github.com/wasm-bindgen/wasm-bindgen/pull/4608)

### Fixed

* Detect more failure scenarios when retrieving the Wasm module.
  [#4556](https://github.com/wasm-bindgen/wasm-bindgen/pull/4556)

* Add a workaround for `TextDecoder` failing in older version of Safari when too many bytes are decoded through it over its lifetime.
  [#4472](https://github.com/wasm-bindgen/wasm-bindgen/pull/4472)

* `TypedArray::from(&[T])` now works reliably across memory reallocations.
  [#4555](https://github.com/wasm-bindgen/wasm-bindgen/pull/4555)

* Fix incorrect memory loading and storing assertions during post-processing.
  [#4554](https://github.com/wasm-bindgen/wasm-bindgen/pull/4554)

* Fix test `--exact` option not working as expected.
  [#4549](https://github.com/wasm-bindgen/wasm-bindgen/pull/4549)

* Fix tables being removed even though they are used by stack closures.
  [#4119](https://github.com/wasm-bindgen/wasm-bindgen/pull/4564)

* Skip `__wasm_call_ctors` which we don't want to interpret.
  [#4562](https://github.com/wasm-bindgen/wasm-bindgen/pull/4562)

* Fix infinite recursion caused by the lack of proc-macro hygiene.
  [#4601](https://github.com/wasm-bindgen/wasm-bindgen/pull/4601)

* Fix running coverage with no_modules.
  [#4604](https://github.com/wasm-bindgen/wasm-bindgen/pull/4604)

* Fix proc-macro hygiene with `core`.
  [#4606](https://github.com/wasm-bindgen/wasm-bindgen/pull/4606)

### Removed

* Crates intended purely for internal consumption by the wasm-bindgen CLI will no longer be published:
  [#4608](https://github.com/wasm-bindgen/wasm-bindgen/pull/4608)

  * `wasm-bindgen-externref-xform`
  * `wasm-bindgen-multi-value-xform`
  * `wasm-bindgen-threads-xform`
  * `wasm-bindgen-wasm-conventions`
  * `wasm-bindgen-wasm-interpreter`

--------------------------------------------------------------------------------

## [0.2.100](https://github.com/wasm-bindgen/wasm-bindgen/compare/0.2.99...0.2.100)

Released 2025-01-12

### Added

* Add attributes to overwrite return (``unchecked_return_type`) and parameter types (`unchecked_param_type`), descriptions (`return_description` and `param_description`) as well as parameter names (`js_name`) for exported functions and methods. See the guide for more details.
  [#4394](https://github.com/rustwasm/wasm-bindgen/pull/4394)

* Add a `copy_to_uninit()` method to all `TypedArray`s. It takes `&mut [MaybeUninit<T>]` and returns `&mut [T]`.
  [#4340](https://github.com/rustwasm/wasm-bindgen/pull/4340)

* Add test coverage support for Node.js.
  [#4348](https://github.com/rustwasm/wasm-bindgen/pull/4348)

* Support importing memory and using `wasm_bindgen::module()` in Node.js.
  [#4349](https://github.com/rustwasm/wasm-bindgen/pull/4349)

* Add `--list`, `--ignored`, `--exact` and `--nocapture` to `wasm-bindgen-test-runner`, analogous to `cargo test`.
  [#4356](https://github.com/rustwasm/wasm-bindgen/pull/4356)

* Add bindings to `Date.to_locale_time_string_with_options`.
  [#4384](https://github.com/rustwasm/wasm-bindgen/pull/4384)

* `#[wasm_bindgen]` now correctly applies `#[cfg(...)]`s in `struct`s.
  [#4351](https://github.com/rustwasm/wasm-bindgen/pull/4351)

### Changed

* Optional parameters are now typed as `T | undefined | null` to reflect the actual JS behavior.
  [#4188](https://github.com/rustwasm/wasm-bindgen/pull/4188)

* Adding `getter`, `setter`, and `constructor` methods to enums now results in a compiler error. This was previously erroneously allowed and resulted in invalid JS code gen.
  [#4278](https://github.com/rustwasm/wasm-bindgen/pull/4278)

* Handle stuck and failed WebDriver processes when re-trying to start them.
  [#4340](https://github.com/rustwasm/wasm-bindgen/pull/4340)

* Align test output closer to native `cargo test`.
  [#4358](https://github.com/rustwasm/wasm-bindgen/pull/4358)

* Error if URL in `<WEBDRIVER>_REMOTE` can't be parsed instead of just ignoring it.
  [#4362](https://github.com/rustwasm/wasm-bindgen/pull/4362)

* Remove `WASM_BINDGEN_THREADS_MAX_MEMORY` and `WASM_BINDGEN_THREADS_STACK_SIZE`. The maximum memory size can be set via `-Clink-arg=--max-memory=<size>`. The stack size of a thread can be set when initializing the thread via the `default` function.
  [#4363](https://github.com/rustwasm/wasm-bindgen/pull/4363)

* `console.*()` calls in tests are now always intercepted by default. To show them use `--nocapture`. When shown they are always printed in-place instead of after test results, analogous to `cargo test`.
  [#4356](https://github.com/rustwasm/wasm-bindgen/pull/4356)

### Fixed

- Fixed using [JavaScript keyword](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Lexical_grammar#keywords) as identifiers not being handled correctly.
  [#4329](https://github.com/rustwasm/wasm-bindgen/pull/4329)

  - Using JS keywords as `struct` and `enum` names will now error at compile time, instead of causing invalid JS code gen.
  - Using JS keywords that are not valid to call or access properties on will now error at compile time, instead of causing invalid JS code gen if used as:
    1. The first part of a `js_namespace` on imports.
    2. The name of an imported type or constant if the type or constant does not have a `js_namespace` or `module` attribute.
    3. The name of an imported function if the function is not a method and does not have a `js_namespace` or `module` attribute.
  - Using JS keywords on imports in places other than the above will no longer cause the keywords to be escaped as `_{keyword}`.

* Fixed passing large arrays into Rust failing because of internal memory allocations invalidating the memory buffer.
  [#4353](https://github.com/rustwasm/wasm-bindgen/pull/4353)

* Pass along an `ignore` attribute to `unsupported` tests.
  [#4360](https://github.com/rustwasm/wasm-bindgen/pull/4360)

* Use OS provided temporary directory for tests instead of Cargo's `target` directory.
  [#4361](https://github.com/rustwasm/wasm-bindgen/pull/4361)

* Error if URL in `<WEBDRIVER>_REMOTE` can't be parsed.
  [#4362](https://github.com/rustwasm/wasm-bindgen/pull/4362)

* Internal functions are now removed instead of invalidly imported if they are unused.
  [#4366](https://github.com/rustwasm/wasm-bindgen/pull/4366)

* Fixed `no_std` support for all APIs in `web-sys`.
  [#4378](https://github.com/rustwasm/wasm-bindgen/pull/4378)

* Prevent generating duplicate exports for closure conversions.
  [#4380](https://github.com/rustwasm/wasm-bindgen/pull/4380)

--------------------------------------------------------------------------------

## [0.2.99](https://github.com/rustwasm/wasm-bindgen/compare/0.2.98...0.2.99)

Released 2024-12-07

### Fixed

- Mark `wasm-bindgen` v0.2.98 only compatible with `wasm-bindgen-cli` of the same version.
  [#4331](https://github.com/rustwasm/wasm-bindgen/pull/4331)

--------------------------------------------------------------------------------

## [0.2.98](https://github.com/rustwasm/wasm-bindgen/compare/0.2.97...0.2.98)

Released 2024-12-07

### Added

* Add support for compiling with `atomics` for Node.js.
  [#4318](https://github.com/rustwasm/wasm-bindgen/pull/4318)

* Add `WASM_BINDGEN_TEST_DRIVER_TIMEOUT` environment variable to control the timeout to start and connect to the test driver.
  [#4320](https://github.com/rustwasm/wasm-bindgen/pull/4320)

* Add support for number slices of type `MaybeUninit<T>`.
  [#4316](https://github.com/rustwasm/wasm-bindgen/pull/4316)

### Changed

* Remove `once_cell/critical-section` requirement for `no_std` with atomics.
  [#4322](https://github.com/rustwasm/wasm-bindgen/pull/4322)

* `static FOO: Option<T>` now returns `None` if undeclared in JS instead of throwing an error in JS.
  [#4319](https://github.com/rustwasm/wasm-bindgen/pull/4319)

### Fixed

* Fix macro-hygiene for calls to `std::thread_local!`.
  [#4315](https://github.com/rustwasm/wasm-bindgen/pull/4315)

* Fix feature resolver version 1 compatibility.
  [#4327](https://github.com/rustwasm/wasm-bindgen/pull/4327)

--------------------------------------------------------------------------------

## [0.2.97](https://github.com/rustwasm/wasm-bindgen/compare/0.2.96...0.2.97)

Released 2024-11-30

### Fixed

* Fixed `js-sys` and `wasm-bindgen-futures` relying on internal paths of `wasm-bindgen` that are not crate feature additive.
  [#4305](https://github.com/rustwasm/wasm-bindgen/pull/4305)

--------------------------------------------------------------------------------

## [0.2.96](https://github.com/rustwasm/wasm-bindgen/compare/0.2.95...0.2.96)

Released 2024-11-29

### Added

* Added support for the [`HTMLOrSVGElement`](https://html.spec.whatwg.org/#htmlorsvgelement) `mixin`, which is used for all interfaces deriving from `Element`.
  [#4143](https://github.com/rustwasm/wasm-bindgen/pull/4143)

* Added bindings for [MathMLElement](https://www.w3.org/TR/MathML3).
  [#4143](https://github.com/rustwasm/wasm-bindgen/pull/4143)

* Added JSDoc type annotations to C-style enums.
  [#4192](https://github.com/rustwasm/wasm-bindgen/pull/4192)

* Added support for C-style enums with negative discriminants.
  [#4204](https://github.com/rustwasm/wasm-bindgen/pull/4204)

* Added bindings for `MediaStreamTrack.getCapabilities`.
  [#4236](https://github.com/rustwasm/wasm-bindgen/pull/4236)

* Added WASM ABI support for `u128` and `i128`
  [#4222](https://github.com/rustwasm/wasm-bindgen/pull/4222)

* Added support for the `wasm32v1-none` target.
  [#4277](https://github.com/rustwasm/wasm-bindgen/pull/4277)

* Added support for `no_std` to `js-sys`, `web-sys`, `wasm-bindgen-futures` and `wasm-bindgen-test`.
  [#4277](https://github.com/rustwasm/wasm-bindgen/pull/4277)

* Added support for `no_std` to `link_to!`, `static_string` (via `thread_local_v2`) and `throw`.
  [#4277](https://github.com/rustwasm/wasm-bindgen/pull/4277)

* Added environment variables to configure tests: `WASM_BINDGEN_USE_BROWSER`, `WASM_BINDGEN_USE_DEDICATED_WORKER`, `WASM_BINDGEN_USE_SHARED_WORKER` `WASM_BINDGEN_USE_SERVICE_WORKER`, `WASM_BINDGEN_USE_DENO` and `WASM_BINDGEN_USE_NODE_EXPERIMENTAL`. The use of `wasm_bindgen_test_configure!` will overwrite any environment variable.
  [#4295](https://github.com/rustwasm/wasm-bindgen/pull/4295)

### Changed

* String enums now generate private TypeScript types but only if used.
  [#4174](https://github.com/rustwasm/wasm-bindgen/pull/4174)

* Remove unnecessary JSDoc type annotations from generated `.d.ts` files
  [#4187](https://github.com/rustwasm/wasm-bindgen/pull/4187)

* Deprecate `autofocus`, `tabIndex`, `focus()` and `blur()` bindings in favor of bindings on the inherited `Element` class.
  [#4143](https://github.com/rustwasm/wasm-bindgen/pull/4143)

* Optimized ABI performance for `Option<{i32,u32,isize,usize,f32,*const T,*mut T}>`.
  [#4183](https://github.com/rustwasm/wasm-bindgen/pull/4183)

* Deprecate `--reference-types` in favor of automatic target feature detection.
  [#4237](https://github.com/rustwasm/wasm-bindgen/pull/4237)

* `wasm-bindgen-test-runner` now tries to restart the WebDriver on failure, instead of spending its timeout period trying to connect to a non-existing WebDriver.
  [#4267](https://github.com/rustwasm/wasm-bindgen/pull/4267)

* Deprecated `#[wasm_bindgen(thread_local)]` in favor of `#[wasm_bindgen(thread_local_v2)]`, which creates a `wasm_bindgen::JsThreadLocal`. It is similar to `std::thread::LocalKey` but supports `no_std`.
  [#4277](https://github.com/rustwasm/wasm-bindgen/pull/4277)

* Updated the WebGPU API to the current draft as of 2024-11-22.
  [#4290](https://github.com/rustwasm/wasm-bindgen/pull/4290)

* Improved error messages for `self` arguments in invalid positions.
  [#4276](https://github.com/rustwasm/wasm-bindgen/pull/4276)

### Fixed

* Fixed methods with `self: &Self` consuming the object.
  [#4178](https://github.com/rustwasm/wasm-bindgen/pull/4178)

* Fixed unused string enums generating JS values.
  [#4193](https://github.com/rustwasm/wasm-bindgen/pull/4193)

* Fixed triggering lints in testing facilities.
  [#4195](https://github.com/rustwasm/wasm-bindgen/pull/4195)

* Fixed `#[should_panic]` not working with `#[wasm_bindgen_test(unsupported = ...)]`.
  [#4196](https://github.com/rustwasm/wasm-bindgen/pull/4196)

* Fixed potential `null` error when using `JsValue::as_debug_string()`.
  [#4192](https://github.com/rustwasm/wasm-bindgen/pull/4192)

* Fixed generated types when the getter and setter of a property have different types.
  [#4202](https://github.com/rustwasm/wasm-bindgen/pull/4202)

* Fixed generated types when a static getter/setter has the same name as an instance getter/setter.
  [#4202](https://github.com/rustwasm/wasm-bindgen/pull/4202)

* Fixed invalid TypeScript return types for multivalue signatures.
  [#4210](https://github.com/rustwasm/wasm-bindgen/pull/4210)

* Only emit `table.fill` instructions if the bulk-memory proposal is enabled.
  [#4237](https://github.com/rustwasm/wasm-bindgen/pull/4237)

* Fixed calls to `JsCast::instanceof()` not respecting JavaScript namespaces.
  [#4241](https://github.com/rustwasm/wasm-bindgen/pull/4241)

* Fixed imports for functions using `this` and late binding.
  [#4225](https://github.com/rustwasm/wasm-bindgen/pull/4225)

* Don't expose non-functioning implicit constructors to classes when none are provided.
  [#4282](https://github.com/rustwasm/wasm-bindgen/pull/4282)

--------------------------------------------------------------------------------

## [0.2.95](https://github.com/rustwasm/wasm-bindgen/compare/0.2.94...0.2.95)

Released 2024-10-10

### Added

* Added support for implicit discriminants in enums.
  [#4152](https://github.com/rustwasm/wasm-bindgen/pull/4152)

* Added support for `Self` in complex type expressions in methods.
  [#4155](https://github.com/rustwasm/wasm-bindgen/pull/4155)

### Changed

* String enums are no longer generate TypeScript types.
  [#4174](https://github.com/rustwasm/wasm-bindgen/pull/4174)

### Fixed

* Fixed generated setters from WebIDL interface attributes binding to wrong JS method names.
  [#4170](https://github.com/rustwasm/wasm-bindgen/pull/4170)

* Fix string enums showing up in JS documentation and TypeScript bindings without corresponding types.
  [#4175](https://github.com/rustwasm/wasm-bindgen/pull/4175)

--------------------------------------------------------------------------------

## [0.2.94](https://github.com/rustwasm/wasm-bindgen/compare/0.2.93...0.2.94) (YANKED)

Released 2024-10-09

### Added

* Added support for the WebAssembly `Tail Call` proposal.
  [#4111](https://github.com/rustwasm/wasm-bindgen/pull/4111)

* Add bindings for `RTCPeerConnection.setConfiguration(RTCConfiguration)` method.
  [#4105](https://github.com/rustwasm/wasm-bindgen/pull/4105)

* Add bindings to `RTCRtpTransceiverDirection.stopped`.
  [#4102](https://github.com/rustwasm/wasm-bindgen/pull/4102)

* Added experimental support for `Symbol.dispose` via `WASM_BINDGEN_EXPERIMENTAL_SYMBOL_DISPOSE`.
  [#4118](https://github.com/rustwasm/wasm-bindgen/pull/4118)

* Added bindings for the draft [WebRTC Encoded Transform](https://www.w3.org/TR/webrtc-encoded-transform) spec.
  [#4125](https://github.com/rustwasm/wasm-bindgen/pull/4125)

* Added `Debug` implementation to `JsError`.
  [#4136](https://github.com/rustwasm/wasm-bindgen/pull/4136)

* Added support for `js_name` and `skip_typescript` attributes for string enums.
  [#4147](https://github.com/rustwasm/wasm-bindgen/pull/4147)

* Added `unsupported` crate to `wasm_bindgen_test(unsupported = test)` as a way of running tests on non-Wasm targets as well.
  [#4150](https://github.com/rustwasm/wasm-bindgen/pull/4150)

* Added additional bindings for methods taking buffer view types (e.g. `&[u8]`) with corresponding JS types (e.g. `Uint8Array`).
  [#4156](https://github.com/rustwasm/wasm-bindgen/pull/4156)

* Added additional bindings for setters from WebIDL interface attributes with applicaple parameter types of just `JsValue`.
  [#4156](https://github.com/rustwasm/wasm-bindgen/pull/4156)

### Changed

* Implicitly enable reference type and multivalue transformations if the module already makes use of the corresponding target features.
  [#4133](https://github.com/rustwasm/wasm-bindgen/pull/4133)

* Updated Gamepad API.
  [#4134](https://github.com/rustwasm/wasm-bindgen/pull/4134)

* Deprecated `Gamepad::display_id` and `GamepadHapticActuator::type_`.
  [#4134](https://github.com/rustwasm/wasm-bindgen/pull/4134)

* Removed `GamepadAxisMoveEvent`, `GamepadAxisMoveEventInit`, `GamepadButtonEvent`, `GamepadButtonEventInit` and `GamepadServiceTest`, which were seemingly never implemented by any JS environment.
  [#4134](https://github.com/rustwasm/wasm-bindgen/pull/4134)

* Changed `TextDecoder.decode()` `input` parameter type from `&mut [u8]` to `&[u8]`.
  [#4141](https://github.com/rustwasm/wasm-bindgen/pull/4141)

* Updated the WebGPU API to the current draft as of 2024-10-07.
  [#4145](https://github.com/rustwasm/wasm-bindgen/pull/4145)

* Deprecated generated setters from WebIDL interface attribute taking `JsValue` in favor of newer bindings with specific parameter types.
  [#4156](https://github.com/rustwasm/wasm-bindgen/pull/4156)

### Fixed

* Fixed linked modules emitting snippet files when not using `--split-linked-modules`.
  [#4066](https://github.com/rustwasm/wasm-bindgen/pull/4066)

* Fixed incorrect deprecation warning when passing no parameter into `default()` (`init()`) or `initSync()`.
  [#4074](https://github.com/rustwasm/wasm-bindgen/pull/4074)

* Fixed many proc-macro generated `impl` blocks missing `#[automatically_derived]`, affecting test coverage.
  [#4078](https://github.com/rustwasm/wasm-bindgen/pull/4078)

* Fixed negative `BigInt` values being incorrectly formatted with two minus signs.
  [#4082](https://github.com/rustwasm/wasm-bindgen/pull/4082)
  [#4088](https://github.com/rustwasm/wasm-bindgen/pull/4088)

* Fixed emitted `package.json` structure to correctly specify its dependencies
  [#4091](https://github.com/rustwasm/wasm-bindgen/pull/4091)

* Fixed returning `Option<Enum>` now correctly has the `| undefined` type in TS bindings.
  [#4137](https://github.com/rustwasm/wasm-bindgen/pull/4137)

* Fixed enum variant name collisions with object prototype fields.
  [#4137](https://github.com/rustwasm/wasm-bindgen/pull/4137)

* Fixed multiline doc comment alignment and remove empty ones entirely.
  [#4135](https://github.com/rustwasm/wasm-bindgen/pull/4135)

* Fixed `experimental-nodejs-module` target when used with `#[wasm_bindgen(start)]`.
  [#4093](https://github.com/rustwasm/wasm-bindgen/pull/4093)

* Fixed error when importing very large JS files.
  [#4146](https://github.com/rustwasm/wasm-bindgen/pull/4146)

* Specify `"type": "module"` when deploying to nodejs-module
  [#4092](https://github.com/rustwasm/wasm-bindgen/pull/4092)

* Fixed string enums not generating TypeScript types.
  [#4147](https://github.com/rustwasm/wasm-bindgen/pull/4147)

* Bindings that take buffer view types (e.g. `&[u8]`) as parameters will now correctly return a `Result` when they might not support a backing `SharedArrayBuffer`. This only applies to new and unstable APIs, which won't cause a breaking in the API.
  [#4156](https://github.com/rustwasm/wasm-bindgen/pull/4156)

--------------------------------------------------------------------------------

## [0.2.93](https://github.com/rustwasm/wasm-bindgen/compare/0.2.92...0.2.93)

Released 2024-08-13

### Added

* Allow exporting functions named `default`. Throw error in wasm-bindgen-cli if --target web and
  an exported symbol is named `default`.
  [#3930](https://github.com/rustwasm/wasm-bindgen/pull/3930)

* Added support for arbitrary expressions when using `#[wasm_bindgen(typescript_custom_section)]`.
  [#3901](https://github.com/rustwasm/wasm-bindgen/pull/3901)

* Implement `From<NonNull<T>>` for `JsValue`.
  [#3877](https://github.com/rustwasm/wasm-bindgen/pull/3877)

* Add method `copy_within` for TypedArray, add methods `find_last`,`find_last_index` for Array.
  [#3888](https://github.com/rustwasm/wasm-bindgen/pull/3888)

* Added support for returning `Vec`s from async functions.
  [#3630](https://github.com/rustwasm/wasm-bindgen/pull/3630)

* Added bindings for `InputDeviceInfo` and `MediaTrackCapabilities`.
  [#3935](https://github.com/rustwasm/wasm-bindgen/pull/3935)

* Add bindings for `RTCRtpReceiver.getCapabilities(DOMString)` method.
  [#3941](https://github.com/rustwasm/wasm-bindgen/pull/3941)

* Add bindings for `VisualViewport`.
  [#3931](https://github.com/rustwasm/wasm-bindgen/pull/3931)

* Add bindings for `queueMicrotask`.
  [#3981](https://github.com/rustwasm/wasm-bindgen/pull/3981)

* Add experimental bindings for User Agent Client Hints API
  [#3989](https://github.com/rustwasm/wasm-bindgen/pull/3989)

* Add bindings for `FocusOptions`.
  [#3996](https://github.com/rustwasm/wasm-bindgen/pull/3996)

* Add bindings for `RTCRtpReceiver.jitterBufferTarget`.
  [#3968](https://github.com/rustwasm/wasm-bindgen/pull/3968)

* Generate getters for all WebIDL dictionary types.
  [#3993](https://github.com/rustwasm/wasm-bindgen/pull/3993)

* Support for iterable in WebIDL. Gives `entries`, `keys`, `values` methods for regular and asynchronous, as well as `for_each` for regular, iterables.
  [#3962](https://github.com/rustwasm/wasm-bindgen/pull/3962)

* Add bindings for `HTMLTableCellElement.abbr` and `scope` properties.
  [#3972](https://github.com/rustwasm/wasm-bindgen/pull/3972)

* Add WebIDL definitions relating to `Popover API`.
  [#3977](https://github.com/rustwasm/wasm-bindgen/pull/3977)

* Added the `thread_stack_size` property to the object parameter of `default()` (`init()`) and `initSync()`, making it possible to set the stack size of spawned threads. `__wbindgen_thread_destroy()` now has a third optional parameter for the stack size, the default stack size is assumed when not passing it. When calling from the thread to be destroyed, by passing no parameters, the correct stack size is determined internally.
  [#3995](https://github.com/rustwasm/wasm-bindgen/pull/3995)

* Added bindings to the Device Memory API.
  [#4011](https://github.com/rustwasm/wasm-bindgen/pull/4011)

* Added support for WebIDL records. This added new methods to various APIs, notably `ClipboardItem()`, `GPUDeviceDescriptor.requiredLimits` and `Header()`.
  [#4030](https://github.com/rustwasm/wasm-bindgen/pull/4030)

* Added an official MSRV policy. Library MSRV changes will be accompanied by a minor version bump. CLI tool MSRV can change with any version bump.
  [#4038](https://github.com/rustwasm/wasm-bindgen/pull/4038)

* Added bindings to `NavigatorOptions.vibrate`.
  [#4041](https://github.com/rustwasm/wasm-bindgen/pull/4041)

* Added an experimental Node.JS ES module target, in comparison the current `node` target uses CommonJS, with `--target experimental-nodejs-module` or when testing with `wasm_bindgen_test_configure!(run_in_node_experimental)`.
  [#4027](https://github.com/rustwasm/wasm-bindgen/pull/4027)

* Added importing strings as `JsString` through `#[wasm_bindgen(thread_local, static_string)] static STRING: JsString = "a string literal";`.
  [#4055](https://github.com/rustwasm/wasm-bindgen/pull/4055)

* Added experimental test coverage support for `wasm-bindgen-test-runner`, see the guide for more information.
  [#4060](https://github.com/rustwasm/wasm-bindgen/pull/4060)

### Changed

* Stabilize Web Share API.
  [#3882](https://github.com/rustwasm/wasm-bindgen/pull/3882)

* Generate JS bindings for WebIDL dictionary setters instead of using `Reflect`. This increases the size of the Web API bindings but should be more performant. Also, importing getters/setters from JS now supports specifying the JS attribute name as a string, e.g. `#[wasm_bindgen(method, setter = "x-cdm-codecs")]`.
  [#3898](https://github.com/rustwasm/wasm-bindgen/pull/3898)

* Greatly improve the performance of sending WebIDL 'string enums' across the JavaScript boundary by converting the enum variant string to/from an int.
  [#3915](https://github.com/rustwasm/wasm-bindgen/pull/3915)

* Use `table.fill` when appropriate.
  [#3446](https://github.com/rustwasm/wasm-bindgen/pull/3446)

* Annotated methods in WebCodecs that throw.
  [#3970](https://github.com/rustwasm/wasm-bindgen/pull/3970)

* Update and stabilize the Clipboard API.
  [#3992](https://github.com/rustwasm/wasm-bindgen/pull/3992)

* Deprecate builder-pattern type setters for WebIDL dictionary types and introduce non-mutable setters instead.
  [#3993](https://github.com/rustwasm/wasm-bindgen/pull/3993)

* Allow imported async functions to return any type that can be converted from a `JsValue`.
  [#3919](https://github.com/rustwasm/wasm-bindgen/pull/3919)

* Update Web Authentication API to level 3.
  [#4000](https://github.com/rustwasm/wasm-bindgen/pull/4000)

* Deprecate `AudioBufferSourceNode.onended` and `AudioBufferSourceNode.stop()`.
  [#4020](https://github.com/rustwasm/wasm-bindgen/pull/4020)

* Increase default stack size for spawned threads from 1 to 2 MB.
  [#3995](https://github.com/rustwasm/wasm-bindgen/pull/3995)

* Deprecated parameters to `default` (`init`) and `initSync` in favor of an object.
  [#3995](https://github.com/rustwasm/wasm-bindgen/pull/3995)

* Update `AbortSignal` and `AbortController` according to the WHATWG specification.
  [#4026](https://github.com/rustwasm/wasm-bindgen/pull/4026)

* Update the Indexed DB API.
  [#4027](https://github.com/rustwasm/wasm-bindgen/pull/4027)

* `UnwrapThrowExt for Result` now makes use of the required `Debug` bound to display the error as well.
  [#4035](https://github.com/rustwasm/wasm-bindgen/pull/4035)
  [#4049](https://github.com/rustwasm/wasm-bindgen/pull/4049)

* MSRV of CLI tools bumped to v1.76. This does not affect libraries like `wasm-bindgen`, `js-sys` and `web-sys`!
  [#4037](https://github.com/rustwasm/wasm-bindgen/pull/4037)

* Filtered files in published crates, significantly reducing the package size and notably excluding any bash files.
  [#4046](https://github.com/rustwasm/wasm-bindgen/pull/4046)

* Deprecated `JsStatic` in favor of `#[wasm_bindgen(thread_local)]`, which creates a `std::thread::LocalKey`. The syntax is otherwise the same.
  [#4057](https://github.com/rustwasm/wasm-bindgen/pull/4057)

* Removed `impl Deref for JsStatic` when compiling with `cfg(target_feature = "atomics")`, which was unsound.
  [#4057](https://github.com/rustwasm/wasm-bindgen/pull/4057)

* Updated the WebGPU WebIDL to the current draft as of 2024-08-05.
  [#4062](https://github.com/rustwasm/wasm-bindgen/pull/4062)

* Use object URLs for linked modules without `--split-linked-modules`.
  [#4067](https://github.com/rustwasm/wasm-bindgen/pull/4067)

### Fixed

* Copy port from headless test server when using `WASM_BINDGEN_TEST_ADDRESS`.
  [#3873](https://github.com/rustwasm/wasm-bindgen/pull/3873)

* Fix `catch` not being thread-safe.
  [#3879](https://github.com/rustwasm/wasm-bindgen/pull/3879)

* Fix MSRV compilation.
  [#3927](https://github.com/rustwasm/wasm-bindgen/pull/3927)

* Fix `clippy::empty_docs` lint.
  [#3946](https://github.com/rustwasm/wasm-bindgen/pull/3946)

* Fix missing target features in module when enabling reference types or multi-value transformation.
  [#3967](https://github.com/rustwasm/wasm-bindgen/pull/3967)

* Fixed Rust values getting GC'd while still borrowed.
  [#3940](https://github.com/rustwasm/wasm-bindgen/pull/3940)

* Fixed Rust values not getting GC'd if they were created via. a constructor.
  [#3940](https://github.com/rustwasm/wasm-bindgen/pull/3940)

* Fix triggering `clippy::mem_forget` lint in exported structs.
  [#3985](https://github.com/rustwasm/wasm-bindgen/pull/3985)

* Fix MDN links to static interface methods.
  [#4010](https://github.com/rustwasm/wasm-bindgen/pull/4010)

* Fixed Deno support.
  [#3990](https://github.com/rustwasm/wasm-bindgen/pull/3990)

* Fix `__wbindgen_thread_destroy()` ignoring parameters.
  [#3995](https://github.com/rustwasm/wasm-bindgen/pull/3995)

* Fix `no_std` support and therefor compiling with `default-features = false`.
  [#4005](https://github.com/rustwasm/wasm-bindgen/pull/4005)

* Fix byte order for big-endian platforms.
  [#4015](https://github.com/rustwasm/wasm-bindgen/pull/4015)

* Allow ex/importing structs, functions and parameters named with raw identifiers.
  [#4025](https://github.com/rustwasm/wasm-bindgen/pull/4025)

* Implement a more reliable way to detect the stack pointer.
  [#4036](https://github.com/rustwasm/wasm-bindgen/pull/4036)

* `#[track_caller]` is now always applied on `UnwrapThrowExt` methods when not targeting `wasm32-unknown-unknown`.
  [#4042](https://github.com/rustwasm/wasm-bindgen/pull/4042)

* Fixed linked modules emitting snippet files when not using `--split-linked-modules`.
  [#4066](https://github.com/rustwasm/wasm-bindgen/pull/4066)

--------------------------------------------------------------------------------

## [0.2.92](https://github.com/rustwasm/wasm-bindgen/compare/0.2.91...0.2.92)

Released 2024-03-04

### Added

* Add bindings for `RTCPeerConnectionIceErrorEvent`.
  [#3835](https://github.com/rustwasm/wasm-bindgen/pull/3835)

* Add bindings for `CanvasState.reset()`, affecting `CanvasRenderingContext2D` and `OffscreenCanvasRenderingContext2D`.
  [#3844](https://github.com/rustwasm/wasm-bindgen/pull/3844)

* Add `TryFrom` implementations for `Number`, that allow losslessly converting from 64- and 128-bits numbers.
  [#3847](https://github.com/rustwasm/wasm-bindgen/pull/3847)

* Add support for `Option<*const T>`, `Option<*mut T>` and `NonNull<T>`.
  [#3852](https://github.com/rustwasm/wasm-bindgen/pull/3852)
  [#3857](https://github.com/rustwasm/wasm-bindgen/pull/3857)

* Allow overriding the URL used for headless tests by setting `WASM_BINDGEN_TEST_ADDRESS`.
  [#3861](https://github.com/rustwasm/wasm-bindgen/pull/3861)

### Fixed

* Make .wasm output deterministic when using `--reference-types`.
  [#3851](https://github.com/rustwasm/wasm-bindgen/pull/3851)

* Don't allow invalid Unicode scalar values in `char`.
  [#3866](https://github.com/rustwasm/wasm-bindgen/pull/3866)

--------------------------------------------------------------------------------

## [0.2.91](https://github.com/rustwasm/wasm-bindgen/compare/0.2.90...0.2.91)

Released 2024-02-06

### Added

* Added bindings for the `RTCRtpTransceiver.setCodecPreferences()` and unstable bindings for the `RTCRtpEncodingParameters.scalabilityMode`.
  [#3828](https://github.com/rustwasm/wasm-bindgen/pull/3828)

* Add unstable bindings for the FileSystemAccess API
  [#3810](https://github.com/rustwasm/wasm-bindgen/pull/3810)

* Added support for running tests in shared and service workers with `wasm_bindgen_test_configure!` `run_in_shared_worker` and `run_in_service_worker`.
  [#3804](https://github.com/rustwasm/wasm-bindgen/pull/3804)

* Accept the `--skip` flag with `wasm-bindgen-test-runner`.
  [#3803](https://github.com/rustwasm/wasm-bindgen/pull/3803)

* Introduce environment variable `WASM_BINDGEN_TEST_NO_ORIGIN_ISOLATION` to disable origin isolation for `wasm-bindgen-test-runner`.
  [#3807](https://github.com/rustwasm/wasm-bindgen/pull/3807)

* Add bindings for `USBDevice.forget()`.
  [#3821](https://github.com/rustwasm/wasm-bindgen/pull/3821)

### Changed

* Stabilize `ClipboardEvent`.
  [#3791](https://github.com/rustwasm/wasm-bindgen/pull/3791)

* Use immutable buffers in `SubtleCrypto` methods.
  [#3797](https://github.com/rustwasm/wasm-bindgen/pull/3797)

* Deprecate `wasm_bindgen_test_configure!`s `run_in_worker` in favor of `run_in_dedicated_worker`.
  [#3804](https://github.com/rustwasm/wasm-bindgen/pull/3804)

* Updated the WebGPU WebIDL to the current draft as of 2024-01-30. Note that this retains the previous update's workaround for `GPUPipelineError`, and holds back an update to the `buffer` argument of the `GPUQueue.{writeBuffer,writeTexture}` methods.
  [#3816](https://github.com/rustwasm/wasm-bindgen/pull/3816)

* Deprecate `--weak-refs` and `WASM_BINDGEN_WEAKREF` in favor of automatic run-time detection.
  [#3822](https://github.com/rustwasm/wasm-bindgen/pull/3822)

### Fixed

* Fixed UB when freeing strings received from JS if not using the default allocator.
  [#3808](https://github.com/rustwasm/wasm-bindgen/pull/3808)

* Fixed temporary folder detection by `wasm-bindgen-test-runner` on MacOS.
  [#3817](https://github.com/rustwasm/wasm-bindgen/pull/3817)

* Fixed using `#[wasm_bindgen(js_name = default)]` with `#[wasm_bindgen(module = ...)]`.
  [#3823](https://github.com/rustwasm/wasm-bindgen/pull/3823)

* Fixed nightly build of `wasm-bindgen-futures`.
  [#3827](https://github.com/rustwasm/wasm-bindgen/pull/3827)

--------------------------------------------------------------------------------

## [0.2.90](https://github.com/rustwasm/wasm-bindgen/compare/0.2.89...0.2.90)

Released 2024-01-06

### Fixed

* Fix JS shim default path detection for the no-modules target.
  [#3748](https://github.com/rustwasm/wasm-bindgen/pull/3748)

### Added

* Add bindings for `HTMLFormElement.requestSubmit()`.
  [#3747](https://github.com/rustwasm/wasm-bindgen/pull/3747)

* Add bindings for `RTCRtpSender.getCapabilities(DOMString)` method, `RTCRtpCapabilities`, `RTCRtpCodecCapability` and `RTCRtpHeaderExtensionCapability`.
  [#3737](https://github.com/rustwasm/wasm-bindgen/pull/3737)

* Add bindings for `UserActivation`.
  [#3719](https://github.com/rustwasm/wasm-bindgen/pull/3719)

* Add unstable bindings for the Compression Streams API.
  [#3752](https://github.com/rustwasm/wasm-bindgen/pull/3752)

### Changed

* Stabilize File System API.
  [#3745](https://github.com/rustwasm/wasm-bindgen/pull/3745)

* Stabilize `QueuingStrategy`.
  [#3753](https://github.com/rustwasm/wasm-bindgen/pull/3753)

### Fixed

* Fixed a compiler error when using `#[wasm_bindgen]` inside `macro_rules!`.
  [#3725](https://github.com/rustwasm/wasm-bindgen/pull/3725)

### Removed

* Removed Gecko-only `InstallTriggerData` and Gecko-internal `FlexLineGrowthState`, `GridDeclaration`, `GridTrackState`,
  `RtcLifecycleEvent` and `WebrtcGlobalStatisticsReport` features.
  [#3723](https://github.com/rustwasm/wasm-bindgen/pull/3723)

--------------------------------------------------------------------------------

## [0.2.89](https://github.com/rustwasm/wasm-bindgen/compare/0.2.88...0.2.89)

Released 2023-11-27.

### Added

* Add additional constructor to `DataView` for `SharedArrayBuffer`.
  [#3695](https://github.com/rustwasm/wasm-bindgen/pull/3695)

* Stabilize `wasm_bindgen::module()`.
  [#3690](https://github.com/rustwasm/wasm-bindgen/pull/3690)

### Fixed

* The DWARF section is now correctly modified instead of leaving it in a broken state.
  [#3483](https://github.com/rustwasm/wasm-bindgen/pull/3483)

* Fixed an issue where `#[wasm_bindgen]` automatically derived the `TryFrom` trait for any struct, preventing custom `TryFrom<JsValue>` implementations. It has been updated to utilize a new `TryFromJsValue` trait instead.
  [#3709](https://github.com/rustwasm/wasm-bindgen/pull/3709)

* Update the TypeScript signature of `__wbindgen_thread_destroy` to indicate that it's parameters are optional.
  [#3703](https://github.com/rustwasm/wasm-bindgen/pull/3703)

### Removed

* Removed Gecko-internal dictionary bindings `Csp`, `CspPolicies`, `CspReport` and `CspReportProperties`.
  [#3721](https://github.com/rustwasm/wasm-bindgen/pull/3721)

--------------------------------------------------------------------------------

## [0.2.88](https://github.com/rustwasm/wasm-bindgen/compare/0.2.87...0.2.88) (YANKED)

Released 2023-11-01

### Added

* Add bindings for `RTCRtpTransceiverInit.sendEncodings`.
  [#3642](https://github.com/rustwasm/wasm-bindgen/pull/3642)

* Add bindings for the Web Locks API to `web-sys`.
  [#3604](https://github.com/rustwasm/wasm-bindgen/pull/3604)

* Add bindings for `ViewTransition` to `web-sys`.
  [#3598](https://github.com/rustwasm/wasm-bindgen/pull/3598)

* Extend `AudioContext` with unstable features supporting audio sink configuration.
  [#3433](https://github.com/rustwasm/wasm-bindgen/pull/3433)

* Add bindings for `WebAssembly.Tag` and `WebAssembly.Exception`.
  [#3484](https://github.com/rustwasm/wasm-bindgen/pull/3484)

* Re-export `wasm-bindgen` from `js-sys`, `web-sys` and `wasm-bindgen-futures`.
  [#3466](https://github.com/rustwasm/wasm-bindgen/pull/3466)
  [#3601](https://github.com/rustwasm/wasm-bindgen/pull/3601)

* Re-export `js-sys` from `web-sys` and `wasm-bindgen-futures`.
  [#3466](https://github.com/rustwasm/wasm-bindgen/pull/3466)
  [#3601](https://github.com/rustwasm/wasm-bindgen/pull/3601)

* Add bindings for async variants of `Atomics.wait`.
  [#3504](https://github.com/rustwasm/wasm-bindgen/pull/3504)

* Add bindings for `WorkerGlobalScope.performance`.
  [#3506](https://github.com/rustwasm/wasm-bindgen/pull/3506)

* Add support for installing pre-built artifacts of `wasm-bindgen-cli`
  via `cargo binstall wasm-bindgen-cli`.
  [#3544](https://github.com/rustwasm/wasm-bindgen/pull/3544)

* Add bindings for `RTCDataChannel.id`.
  [#3547](https://github.com/rustwasm/wasm-bindgen/pull/3547)

* Add bindings for `HTMLElement.inert`.
  [#3557](https://github.com/rustwasm/wasm-bindgen/pull/3557)

* Add unstable bindings for the Prioritized Task Scheduling API.
  [#3566](https://github.com/rustwasm/wasm-bindgen/pull/3566)

* Add bindings for `CssStyleSheet` constructor and `replace(_sync)` methods.
  [#3573](https://github.com/rustwasm/wasm-bindgen/pull/3573)

* Add bindings for `CanvasTransform.setTransform(DOMMatrix2DInit)`.
  [#3580](https://github.com/rustwasm/wasm-bindgen/pull/3580)

* Add a `crate` attribute to the `wasm_bindgen_test` proc-macro to specify a
  non-default path to the `wasm-bindgen-test` crate.
  [#3593](https://github.com/rustwasm/wasm-bindgen/pull/3593)

* Add support for passing `Vec`s of exported Rust types and strings to/from JS.
  [#3554](https://github.com/rustwasm/wasm-bindgen/pull/3554)

* Implement `TryFrom<JsValue>` for exported Rust types and strings.
  [#3554](https://github.com/rustwasm/wasm-bindgen/pull/3554)

* Handle the `#[ignore = "reason"]` attribute with the `wasm_bindgen_test`
  proc-macro and accept the `--include-ignored` flag with `wasm-bindgen-test-runner`.
  [#3644](https://github.com/rustwasm/wasm-bindgen/pull/3644)

* Added missing additions to the Notification API.
  [#3667](https://github.com/rustwasm/wasm-bindgen/pull/3667)

### Changed

* Updated the WebGPU WebIDL.
  The optional `message` argument of [`GPUPipelineError`](https://www.w3.org/TR/webgpu/#gpupipelineerror)'s constructor has been manually specified as a required argument,
  because required arguments occurring after optional arguments are currently not supported by the generator.
  [#3480](https://github.com/rustwasm/wasm-bindgen/pull/3480)

* Replaced `curl` with `ureq`. By default we now use Rustls instead of OpenSSL.
  [#3511](https://github.com/rustwasm/wasm-bindgen/pull/3511)

* Changed mutability of the argument `buffer` in `write` functions to immutable for `FileSystemSyncAccessHandle` and `FileSystemWritableFileStream`.
  It was also automatically changed for `IdbFileHandle`, which is deprecated.
  [#3537](https://github.com/rustwasm/wasm-bindgen/pull/3537)

* Changed behavior when compiling to `wasm32-wasi` to match `wasm32-emscripten` and
  non-Wasm targets, generating a stub that panics when called rather than a wasm-
  bindgen placeholder.
  [#3233](https://github.com/rustwasm/wasm-bindgen/pull/3233)

* Changed constructor implementation in generated JS bindings, it is now
  possible to override methods from generated JS classes using inheritance.
  When exported constructors return `Self`.
  [#3562](https://github.com/rustwasm/wasm-bindgen/pull/3562)

* Made `wasm-bindgen` forwards-compatible with the standard C ABI.
  [#3595](https://github.com/rustwasm/wasm-bindgen/pull/3595)

* Changed the design of the internal `WasmAbi` trait. Rather than marking a type
  which can be passed directly as a parameter/result to/from JS, it now lets
  types specify how they can be split into / recreated from multiple primitive
  types which are then passed to/from JS.
  `WasmPrimitive` now serves the old function of `WasmAbi`, minus allowing
  `#[repr(C)]` types.
  [#3595](https://github.com/rustwasm/wasm-bindgen/pull/3595)

* Use `queueMicrotask` in `wasm-bindgen-futures` for scheduling tasks on the next tick.
  If that is not available, use the previous `Promise.then` mechanism as a fallback.
  This should avoid quirks, like exceptions thrown get now properly reported
  as normal exceptions rather than as rejected promises.
  [#3611](https://github.com/rustwasm/wasm-bindgen/pull/3611)

* Improved TypeScript bindings to accurately reference Rust enum types in function signatures,
  enhancing type safety and compatibility.
  [#3647](https://github.com/rustwasm/wasm-bindgen/pull/3647)

* Throw an error on enum name collisions, previously only one enum would be emitted.
  [#3669](https://github.com/rustwasm/wasm-bindgen/pull/3669)

### Fixed

* Fixed `wasm_bindgen` macro to handle raw identifiers in field names.
  [#3621](https://github.com/rustwasm/wasm-bindgen/pull/3621)

* Fixed bindings and comments for `Atomics.wait`.
  [#3509](https://github.com/rustwasm/wasm-bindgen/pull/3509)

* Fixed `wasm_bindgen_test` macro to handle raw identifiers in test names.
  [#3541](https://github.com/rustwasm/wasm-bindgen/pull/3541)

* Fixed Cargo license field to follow the SPDX 2.1 license expression standard.
  [#3529](https://github.com/rustwasm/wasm-bindgen/pull/3529)

* Use fully qualified paths in the `wasm_bindgen_test` macro.
  [#3549](https://github.com/rustwasm/wasm-bindgen/pull/3549)

* Fixed bug allowing JS primitives to be returned from exported constructors.
  [#3562](https://github.com/rustwasm/wasm-bindgen/pull/3562)

* Fixed optional parameters in JSDoc.
  [#3577](https://github.com/rustwasm/wasm-bindgen/pull/3577)

* Use re-exported `js-sys` from `wasm-bindgen-futures` to account for
  non-default path specified by the `crate` attribute in `wasm_bindgen_futures`
  proc-macro.
  [#3601](https://github.com/rustwasm/wasm-bindgen/pull/3601)

* Fix bug with function arguments coming from `macro_rules!`.
  [#3625](https://github.com/rustwasm/wasm-bindgen/pull/3625)

* Fix some calls to `free()` missing alignment.
  [#3639](https://github.com/rustwasm/wasm-bindgen/pull/3639)

* Fix wrong ABI for raw pointers.
  [#3655](https://github.com/rustwasm/wasm-bindgen/pull/3655)

### Removed

* Removed `ReadableStreamByobReader::read_with_u8_array()` because it doesn't work with Wasm.
  [#3582](https://github.com/rustwasm/wasm-bindgen/pull/3582)

* Removed `GetNotificationOptions`, `NotificationBehavior` and `Notification.get()` because
  they don't exist anymore.

--------------------------------------------------------------------------------

## [0.2.87](https://github.com/rustwasm/wasm-bindgen/compare/0.2.86...0.2.87)

Released 2023-06-12.

### Added

* Implemented `IntoIterator` for `Array`.
  [#3477](https://github.com/rustwasm/wasm-bindgen/pull/3477)

### Changed

* Deprecate `HtmlMenuItemElement` and parts of `HtmlMenuElement`.
  [#3448](https://github.com/rustwasm/wasm-bindgen/pull/3448)

* Stabilize `ResizeObserver`.
  [#3459](https://github.com/rustwasm/wasm-bindgen/pull/3459)

### Fixed

* Take alignment into consideration during (de/re)allocation.
  [#3463](https://github.com/rustwasm/wasm-bindgen/pull/3463)

--------------------------------------------------------------------------------

## 0.2.86

Released 2023-05-16.

[changes](https://github.com/rustwasm/wasm-bindgen/compare/0.2.85...0.2.86)

--------------------------------------------------------------------------------

## 0.2.85

Released 2023-05-09.

[changes](https://github.com/rustwasm/wasm-bindgen/compare/0.2.84...0.2.85)

--------------------------------------------------------------------------------

## 0.2.84

Released 2023-02-01.

[changes](https://github.com/rustwasm/wasm-bindgen/compare/0.2.83...0.2.84)

--------------------------------------------------------------------------------

## 0.2.83

Released 2022-09-12.

[changes](https://github.com/rustwasm/wasm-bindgen/compare/0.2.82...0.2.83)

--------------------------------------------------------------------------------

## 0.2.82

Released 2022-07-25.

[changes](https://github.com/rustwasm/wasm-bindgen/compare/0.2.81...0.2.82)

--------------------------------------------------------------------------------

## 0.2.81

Released 2022-06-14.

[changes](https://github.com/rustwasm/wasm-bindgen/compare/0.2.80...0.2.81)

--------------------------------------------------------------------------------

## 0.2.80

Released 2022-04-04.

[changes](https://github.com/rustwasm/wasm-bindgen/compare/0.2.79...0.2.80)

--------------------------------------------------------------------------------

## 0.2.79

Released 2022-01-19.

[changes](https://github.com/rustwasm/wasm-bindgen/compare/0.2.78...0.2.79)

--------------------------------------------------------------------------------

## 0.2.78

Released 2021-09-15.

[changes](https://github.com/rustwasm/wasm-bindgen/compare/0.2.77...0.2.78)

--------------------------------------------------------------------------------

## 0.2.77

Released 2021-09-08.

[changes](https://github.com/rustwasm/wasm-bindgen/compare/0.2.76...0.2.77)

--------------------------------------------------------------------------------

## 0.2.76

Released 2021-08-19.

[changes](https://github.com/rustwasm/wasm-bindgen/compare/0.2.75...0.2.76)

--------------------------------------------------------------------------------

## 0.2.75

Released 2021-08-02.

[changes](https://github.com/rustwasm/wasm-bindgen/compare/0.2.74...0.2.75)

--------------------------------------------------------------------------------

## 0.2.74

Released 2021-05-10.

[changes](https://github.com/rustwasm/wasm-bindgen/compare/0.2.73...0.2.74)

--------------------------------------------------------------------------------

## 0.2.73

Released 2021-03-29.

[changes](https://github.com/rustwasm/wasm-bindgen/compare/0.2.72...0.2.73)

--------------------------------------------------------------------------------

## 0.2.72

Released 2021-03-18.

[changes](https://github.com/rustwasm/wasm-bindgen/compare/0.2.71...0.2.72)

--------------------------------------------------------------------------------

## 0.2.71

Released 2021-02-26.

[changes](https://github.com/rustwasm/wasm-bindgen/compare/0.2.70...0.2.71)

--------------------------------------------------------------------------------

## 0.2.70

Released 2021-01-25.

[changes](https://github.com/rustwasm/wasm-bindgen/compare/0.2.69...0.2.70)

--------------------------------------------------------------------------------

## 0.2.69

Released 2020-11-30.

### Added

* Unstable bindings for WebBluetooth have been added.
  [#2311](https://github.com/rustwasm/wasm-bindgen/pull/2311)

* Unstable bindings for WebUSB have been added.
  [#2345](https://github.com/rustwasm/wasm-bindgen/pull/2345)

* Renaming a struct field with `js_name` is now supported.
  [#2360](https://github.com/rustwasm/wasm-bindgen/pull/2360)

* The WebGPU WebIDL has been updated.
  [#2353](https://github.com/rustwasm/wasm-bindgen/pull/2353)

### Fixed

* The ImageCapture APIs of web-sys have been moved to unstable and were fixed.
  [#2348](https://github.com/rustwasm/wasm-bindgen/pull/2348)

* Bindings for `waitAsync` have been updated.
  [#2362](https://github.com/rustwasm/wasm-bindgen/pull/2362)

--------------------------------------------------------------------------------

## 0.2.68

Released 2020-09-08.

### Added

* Add userVisibleOnly property to PushSubscriptionOptionsInit.
  [#2288](https://github.com/rustwasm/wasm-bindgen/pull/2288)

### Fixed

* TypeScript files now import `*.wasm` instead of bare files.
  [#2283](https://github.com/rustwasm/wasm-bindgen/pull/2283)

* Usage of `externref` now appropriately resizes the table by using 2x the
  previous capacity, fixing a performance issue with lots of externref objects.
  [#2294](https://github.com/rustwasm/wasm-bindgen/pull/2294)

* Compatibility with the latest Firefox WebDriver has been fixed.
  [#2301](https://github.com/rustwasm/wasm-bindgen/pull/2301)

* Non deterministic output with closures has been fixed.
  [#2304](https://github.com/rustwasm/wasm-bindgen/pull/2304)

### Updated

* The WebGPU WebIDL was updated.
  [#2267](https://github.com/rustwasm/wasm-bindgen/pull/2267)

--------------------------------------------------------------------------------

## 0.2.67

Released 2020-07-28.

### Added

* A `--reference-types` flag was added to the CLI.
  [#2257](https://github.com/rustwasm/wasm-bindgen/pull/2257)

### Fixed

* Breakage with `Closure::forget` in 0.2.66 was fixed.
  [#2258](https://github.com/rustwasm/wasm-bindgen/pull/2258)

--------------------------------------------------------------------------------

## 0.2.66

Released 2020-07-28.

### Added

* Reverse mappings from value to name are now available in JS bindings of enums.
  [#2240](https://github.com/rustwasm/wasm-bindgen/pull/2240)

### Fixed

* Functions using a return pointer in threaded programs now correctly load and
  store return values in a way that doesn't interfere with other threads.
  [#2249](https://github.com/rustwasm/wasm-bindgen/pull/2249)

* Support for weak references has been updated and a `--weak-refs` flag is now
  available in the CLI for enabling weak references.
  [#2248](https://github.com/rustwasm/wasm-bindgen/pull/2248)

--------------------------------------------------------------------------------

## 0.2.65

Released 2020-07-15.

### Added

* Functions from JS can now be natively imported as `async` and will use
  promises under the hood.
  [#2196](https://github.com/rustwasm/wasm-bindgen/pull/2196)

### Changed

* Encoding for the reference types proposal has been updated to the latest
  version of the spec.
  [#2234](https://github.com/rustwasm/wasm-bindgen/pull/2234)

--------------------------------------------------------------------------------

## 0.2.64

Released 2020-06-29.

### Added

* Nested namespaces for imports can now be specified.
  [#2105](https://github.com/rustwasm/wasm-bindgen/pull/2105)

* A `deno` target has been added.
  [#2176](https://github.com/rustwasm/wasm-bindgen/pull/2176)

### Fixed

* Getters/setters that consume the original object have been fixed to invalidate
  the object correctly.
  [#2172](https://github.com/rustwasm/wasm-bindgen/pull/2172)

* Compatibility with nightly threading in LLVM has been fixed.
  [#2183](https://github.com/rustwasm/wasm-bindgen/pull/2183)

* Trailing space in generated doc comments is now removed.
  [#2210](https://github.com/rustwasm/wasm-bindgen/pull/2210)

--------------------------------------------------------------------------------

## 0.2.63

Released 2020-05-27.

### Added

* A new example about using WebRTC has been added.
  [#2131](https://github.com/rustwasm/wasm-bindgen/pull/2131)

* The `Blob.stream()` method has been added.
  [#2140](https://github.com/rustwasm/wasm-bindgen/pull/2140)
  [#2142](https://github.com/rustwasm/wasm-bindgen/pull/2142)

### Changed

* The encoding and implementation of WebAssembly reference types has been sync'd
  with the latest upstream specification.
  [#2125](https://github.com/rustwasm/wasm-bindgen/pull/2125)

### Fixed

* Test functions names will no longer collide with test intrinsic names.
  [#2123](https://github.com/rustwasm/wasm-bindgen/pull/2123)

* Fixed warnings with `#[must_use]` types in generated code.
  [#2144](https://github.com/rustwasm/wasm-bindgen/pull/2144)

* Fixed compatibility with latest Rust nightlies.
  [#2159](https://github.com/rustwasm/wasm-bindgen/pull/2159)

--------------------------------------------------------------------------------

## 0.2.62

Released 2020-05-01.

### Fixed

* Usage of `require` has been fixed with Webpack 5.
  [#2115](https://github.com/rustwasm/wasm-bindgen/pull/2115)

--------------------------------------------------------------------------------

## 0.2.61

Released 2020-04-29.

### Added

* Exported Rust `enum` types can now be renamed with `js_name`.
  [#2071](https://github.com/rustwasm/wasm-bindgen/pull/2071)

* More comments are copied to JS/TS files, and comments should no longer
  accidentally have escape sequences in them.
  [#2070](https://github.com/rustwasm/wasm-bindgen/pull/2070)

* Experimental bindings for the Clipboard browser APIs have been added.
  [#2100](https://github.com/rustwasm/wasm-bindgen/pull/2100)

### Changed

* WebGPU bindings have been updated.
  [#2080](https://github.com/rustwasm/wasm-bindgen/pull/2080)

* `setBindGroup` methods for WebIDL now take immutable slices instead of mutable
  slices.
  [#2087](https://github.com/rustwasm/wasm-bindgen/pull/2087)

* JS code generation for `catch` functions has been improved.
  [#2098](https://github.com/rustwasm/wasm-bindgen/pull/2098)

* Usage of NPM dependencies with the `web` target is no longer an error.
  [#2103](https://github.com/rustwasm/wasm-bindgen/pull/2103)

### Fixed

* Combining `js_name` with `getter` and `setter` has now been fixed.
  [#2074](https://github.com/rustwasm/wasm-bindgen/pull/2074)

* Importing global names which conflict with other namespaces should now work
  correctly.
  [#2057](https://github.com/rustwasm/wasm-bindgen/pull/2057)

* Acquiring the global JS object has been fixed for Firefox extension content
  scripts.
  [#2099](https://github.com/rustwasm/wasm-bindgen/pull/2099)

* The output of `wasm-bindgen` is now compatible with Webpack 5 and the updated
  version of the Wasm ESM integration specification.
  [#2110](https://github.com/rustwasm/wasm-bindgen/pull/2099)

--------------------------------------------------------------------------------

## 0.2.60

Released 2020-03-25.

### Added

* The `js_sys` types are now more accurately reflected in TypeScript.
  [#2028](https://github.com/rustwasm/wasm-bindgen/pull/2028)

* The timeout in `wasm-bindgen-test-runner`'s timeout can now be configured via
  `WASM_BINDGEN_TEST_TIMEOUT`.
  [#2036](https://github.com/rustwasm/wasm-bindgen/pull/2036)

* WebIDL for WebXR has been added.
  [#2000](https://github.com/rustwasm/wasm-bindgen/pull/2000)

### Changed

* The WebIDL for WebGPU has been updated.
  [#2037](https://github.com/rustwasm/wasm-bindgen/pull/2037)

--------------------------------------------------------------------------------

## 0.2.59

Released 2020-03-03.

### Added

* The `js_sys::Number` type now has a number of JS-number associated constants
  on it now.
  [#1965](https://github.com/rustwasm/wasm-bindgen/pull/1965)

* The `getTransform` method on `CanvasRenderingContext2D` has been added.
  [#1966](https://github.com/rustwasm/wasm-bindgen/pull/1966)

* Initial experimental support was added for electron targets with a new
  `--omit-imports` flag.
  [#1958](https://github.com/rustwasm/wasm-bindgen/pull/1958)

* Optional struct fields are now reflected idiomatically in TypeScript.
  [#1990](https://github.com/rustwasm/wasm-bindgen/pull/1990)

* Typed arrays in `js_sys` now have `get_index` and `set_index` methods.
  [#2001](https://github.com/rustwasm/wasm-bindgen/pull/2001)

* The `web_sys::Blob` type has been updated with `arrayBuffer` and `text`
  methods.
  [#2008](https://github.com/rustwasm/wasm-bindgen/pull/2008)

* Support for unstable browser interfaces has now been added. By compiling
  `web_sys` with `--cfg web_sys_unstable_apis` (typically via `RUSTFLAGS`)
  you'll be able to access all bound WebIDL functions, even those like GPU
  support on the web, which has now also had its WebIDL updated.
  [#1997](https://github.com/rustwasm/wasm-bindgen/pull/1997)

* The compile time for `web_sys` has been massively reduced by pre-generating
  Rust code from WebIDL. It is also readable now since it generates
  `#[wasm_bindgen]` annotations instead of expanded code.
  [#2012](https://github.com/rustwasm/wasm-bindgen/pull/2012)

* A new `typescript_type` attribute can be used to specify the TypeScript type
  for an `extern` type. [#2012](https://github.com/rustwasm/wasm-bindgen/pull/2012)

* It is now possible to use string values with `#[wasm_bindgen]` `enum`s.
  [#2012](https://github.com/rustwasm/wasm-bindgen/pull/2012)

* A new `skip_tyepscript` attribute is recognized to skip generating TypeScript
  bindings for a function or type.
  [#2016](https://github.com/rustwasm/wasm-bindgen/pull/2016)

### Changed

* More `uniformMatrix*` bindings now are whitelisted take shared slice instead
  of a mutable slice.
  [#1957](https://github.com/rustwasm/wasm-bindgen/pull/1957)

* Non-`dependency` keys in `package.json` are now ignored instead of error'd
  about.
  [#1969](https://github.com/rustwasm/wasm-bindgen/pull/1969)

* WebGPU has been removed from `web_sys` since it was outdated and didn't work
  anywhere anyway.
  [#1972](https://github.com/rustwasm/wasm-bindgen/pull/1972)

* The JS heap of objects managed by wasm-bindgen has had its definition
  tightended up a bit.
  [#1987](https://github.com/rustwasm/wasm-bindgen/pull/1987)

* The `self` identifier is no longer used on the `no-modules` target, making it a
  bit more flexible in more environments.
  [#1995](https://github.com/rustwasm/wasm-bindgen/pull/1995)

* The wasm-loading logic is now more flexible and can take promises as well.
  [#1996](https://github.com/rustwasm/wasm-bindgen/pull/1996)

* JS glue for closures is now deduplicated.
  [#2002](https://github.com/rustwasm/wasm-bindgen/pull/2002)

* The `web_sys` crate now emits more accurate TypeScript definitions using named
  types instead of `any` everywhere.
  [#1998](https://github.com/rustwasm/wasm-bindgen/pull/1998)

* The `send_with_u8_array` methods in `web_sys` are whitelisted to take shared
  slices instead of mutable slices.
  [#2015](https://github.com/rustwasm/wasm-bindgen/pull/2015)

--------------------------------------------------------------------------------

## 0.2.58

Released 2020-01-07.

### Added

* When using the `no-modules` output type the initialization path for the wasm
  file is now optional if it can be inferred from the current JS script.
  [#1938](https://github.com/rustwasm/wasm-bindgen/pull/1938)

### Fixed

* TypeScript for struct methods that have floats has been fixed.
  [#1945](https://github.com/rustwasm/wasm-bindgen/pull/1945)

--------------------------------------------------------------------------------

## 0.2.57

Released 2020-01-06.

### Fixed

* The `js_sys::Promise` type is now marked as `#[must_use]`
  [#1927](https://github.com/rustwasm/wasm-bindgen/pull/1927)

* Duplicate imports of the same name are now handled correctly again.
  [#1942](https://github.com/rustwasm/wasm-bindgen/pull/1942)

--------------------------------------------------------------------------------

## 0.2.56

Released 2019-12-20.

### Added

* Added a `#[wasm_bindgen(inspectable)]` attribute for exported objects to
  generate `toJSON` and `toString` implementations.
  [#1876](https://github.com/rustwasm/wasm-bindgen/pull/1876)

* Support for the most recent interface types proposal has been implemented.
  [#1882](https://github.com/rustwasm/wasm-bindgen/pull/1882)

* Initial support for async iterators has been added.
  [#1895](https://github.com/rustwasm/wasm-bindgen/pull/1895)

* Support for an `async` start function was added.
  [#1905](https://github.com/rustwasm/wasm-bindgen/pull/1905)

* `Array::iter` and `Array::to_vec` methods were added to js-sys.
  [#1909](https://github.com/rustwasm/wasm-bindgen/pull/1909)

### Fixed

* Another webkit-specific WebIDL construct was fixed in web-sys.
  [#1865](https://github.com/rustwasm/wasm-bindgen/pull/1865)

--------------------------------------------------------------------------------

## 0.2.55

Released 2019-11-19.

### Fixed

* Running `wasm-bindgen` over empty anyref modules now works again.
  [#1861](https://github.com/rustwasm/wasm-bindgen/pull/1861)

* Support for multi-value JS engines has been fixed as a Wasm interface types
  polyfill.
  [#1863](https://github.com/rustwasm/wasm-bindgen/pull/1863)

--------------------------------------------------------------------------------

## 0.2.54

Released 2019-11-07.

### Added

* A safe `to_vec` method has been added for typed arrays.
  [#1844](https://github.com/rustwasm/wasm-bindgen/pull/1844)

* A unsafe method `view_mut_raw` has been added to typed arrays.
  [#1850](https://github.com/rustwasm/wasm-bindgen/pull/1850)

* The `HTMLImageElement` WebIDL has been updated with recent features.
  [#1842](https://github.com/rustwasm/wasm-bindgen/pull/1842)

* Binary crates are now supported and `fn main` will be automatically executed
  like the `start` function.
  [#1843](https://github.com/rustwasm/wasm-bindgen/pull/1843)

### Changed

* Some JS glue generation has been tweaked to avoid TypeScript warnings.
  [#1852](https://github.com/rustwasm/wasm-bindgen/pull/1852)

--------------------------------------------------------------------------------

## 0.2.53

Released 2019-10-29.

### Fixed

* A bug with the experimental support for multi-value interface types has been
  fixed.
  [#1839](https://github.com/rustwasm/wasm-bindgen/pull/1839)

--------------------------------------------------------------------------------

## 0.2.52

Released 2019-10-24.

### Added

* The support for wasm-interface-types now uses multi-value by default.
  [#1805](https://github.com/rustwasm/wasm-bindgen/pull/1805)

* The Worklet IDL has been updated.
  [#1817](https://github.com/rustwasm/wasm-bindgen/pull/1817)

* The HTMLInputElement type has selectionStart and selectionEnd properties now.
  [#1811](https://github.com/rustwasm/wasm-bindgen/pull/1811)

* An `unintern` function has been added to remove an interned string from the
  cache.
  [#1828](https://github.com/rustwasm/wasm-bindgen/pull/1828)

### Changed

* Some WebIDL indexing getters have been corrected to reflect that they can
  throw and/or return `undefined`
  [#1789](https://github.com/rustwasm/wasm-bindgen/pull/1789)

### Fixed

* A bug with `TextDecoder` and Safari has been fxied
  [#1789](https://github.com/rustwasm/wasm-bindgen/pull/1789)

--------------------------------------------------------------------------------

## 0.2.51

Released 2019-09-26.

### Added

* The `wasm-bindgen-futures` and `wasm-bindgen-test` crates now require Nightly
  Rust and have a new major version published as a result. These crates now
  support `async`/`await` by default, and they will be supported in the stable
  Rust 1.39.0 release. The previous versions of crates will continue to work on
  stable today.
  [#1741](https://github.com/rustwasm/wasm-bindgen/pull/1741)

* Using `#[wasm_bindgen]` on an `async` function will now work and return a
  `Promise` on the JS side of things.
  [#1754](https://github.com/rustwasm/wasm-bindgen/pull/1754)

* More helper methods for `js_sys::Array` have been added.
  [#1749](https://github.com/rustwasm/wasm-bindgen/pull/1749)

* Initial support for the WebAssembly multi-value proposal has been added.
  [#1764](https://github.com/rustwasm/wasm-bindgen/pull/1764)

* Constructors for `js_sys::Date` with optional parameters has been added.
  [#1759](https://github.com/rustwasm/wasm-bindgen/pull/1759)

* Headless tests can now be run against a remote webdriver client
  [#1744](https://github.com/rustwasm/wasm-bindgen/pull/1744)

### Changed

* The `passStringToWasm` function has been optimized for size.
  [#1736](https://github.com/rustwasm/wasm-bindgen/pull/1736)

### Fixed

* BOM markers will not be preserved when passing strings to/from wasm.
  [#1730](https://github.com/rustwasm/wasm-bindgen/pull/1730)

* Importing a `static` value which isn't a `JsValue` has been fixed.
  [#1784](https://github.com/rustwasm/wasm-bindgen/pull/1784)

* Converting `undefined` to a Rust value via `into_serde` has been fixed.
  [#1783](https://github.com/rustwasm/wasm-bindgen/pull/1783)

* Routine errors are no longer erroneously logged in debug mode.
  [#1788](https://github.com/rustwasm/wasm-bindgen/pull/1788)

--------------------------------------------------------------------------------

## 0.2.50

Released 2019-08-19.

### Added

* Experimental support with a `WASM_INTERFACE_TYPES=1` environment variable has
  been added to emit a Wasm Interface Types custom section, making the output of
  `wasm-bindgen` a single standalone WebAssembly file.
  [#1725](https://github.com/rustwasm/wasm-bindgen/pull/1725)

### Fixed

* Unrelated errors are now no longer accidentally swallowed by the
  `instantiateStreaming` fallback.
  [#1723](https://github.com/rustwasm/wasm-bindgen/pull/1723)

--------------------------------------------------------------------------------

## 0.2.49

Released 2019-08-14.

### Added

* Add binding for `Element.getElementsByClassName`.
  [#1665](https://github.com/rustwasm/wasm-bindgen/pull/1665)

* `PartialEq` and `Eq` are now implemented for all `web-sys` types.
  [#1673](https://github.com/rustwasm/wasm-bindgen/pull/1673)

* The `wasm-bindgen-futures` crate now has support for futures when the
  experimental WebAssembly threading feature is enabled.
  [#1514](https://github.com/rustwasm/wasm-bindgen/pull/1514)

* A new `enable-interning` feature is available to intern strings and reduce the
  cost of transferring strings across the JS/Rust boundary.
  [#1612](https://github.com/rustwasm/wasm-bindgen/pull/1612)

* The `wasm-bindgen` CLI has experimental support for reading native
  `webidl-bindings` custom sections and generating JS glue. This support is in
  addition to Rust's own custom sections and allows using `wasm-bindgen` with
  binaries produced by other than rustc possibly.
  [#1690](https://github.com/rustwasm/wasm-bindgen/pull/1690)

* New environment variables have been added to configure webdriver startup
  arguments.
  [#1703](https://github.com/rustwasm/wasm-bindgen/pull/1703)

* New `JsValue::{is_truthy,is_falsy}` methods are now available.
  [#1638](https://github.com/rustwasm/wasm-bindgen/pull/1638)

### Changed

* JS import shims are now skipped again when they are unnecessary.
  [#1654](https://github.com/rustwasm/wasm-bindgen/pull/1654)

* WebAssembly output files now directly embed the module/name for imports if
  supported for the target and the import, reducing JS shims even further.
  [#1689](https://github.com/rustwasm/wasm-bindgen/pull/1689)

### Fixed

* Support for threads have been updated for LLVM 9 and nightly Rust.
  [#1675](https://github.com/rustwasm/wasm-bindgen/pull/1675)
  [#1688](https://github.com/rustwasm/wasm-bindgen/pull/1688)

* The `anyref` passes in `wasm-bindgen` have seen a number of fixes to improve
  their correctness and get the full test suite running.
  [#1692](https://github.com/rustwasm/wasm-bindgen/pull/1692)
  [#1704](https://github.com/rustwasm/wasm-bindgen/pull/1704)

* Support for `futures-preview 0.3.0-alpha.18` has been added to
  `wasm-bindgen-futures`.
  [#1716](https://github.com/rustwasm/wasm-bindgen/pull/1716)

--------------------------------------------------------------------------------

## 0.2.48

Released 2019-07-11.

### Added

* All typed arrays now implement `From` for the corresponding Rust slice type,
  providing a safe way to create an instance which copies the data.
  [#1620](https://github.com/rustwasm/wasm-bindgen/pull/1620)

* `Function::bind{2,3,4}` are now available in `js-sys`.
  [#1633](https://github.com/rustwasm/wasm-bindgen/pull/1633)

### Changed

* More WebGL methods have been updated to use shared slices instead of mutable
  slices.
  [#1639](https://github.com/rustwasm/wasm-bindgen/pull/1639)

* When using the `bundler` target the import of the Wasm file now uses the
  `.wasm` extension to ensure a Wasm file is loaded.
  [#1646](https://github.com/rustwasm/wasm-bindgen/pull/1646)

* The old internal `Stack` trait has been removed since it is no longer used.
  [#1624](https://github.com/rustwasm/wasm-bindgen/pull/1624)

### Fixed

* The `js_sys::global()` accessor now attempts other strategies before falling
  back to a `Function` constructor which can violate some strict CSP settings.
  [#1650](https://github.com/rustwasm/wasm-bindgen/pull/1649)

* Dropping a `JsFuture` no longer logs a benign error to the console.
  [#1649](https://github.com/rustwasm/wasm-bindgen/pull/1649)

* Fixed an assertion which could happen in some modules when generating
  bindings.
  [#1617](https://github.com/rustwasm/wasm-bindgen/pull/1617)

--------------------------------------------------------------------------------

## 0.2.47

Released 2019-06-19.

### Changed

* The `HtmlHyperlinkElement` should now include more native methods after a
  small edit to the WebIDL.
  [#1604](https://github.com/rustwasm/wasm-bindgen/pull/1604)

* Duplicate names for getters/setters now have a first-class `wasm-bindgen`
  error.
  [#1605](https://github.com/rustwasm/wasm-bindgen/pull/1605)

### Fixed

* TypeScript definition of `init` with `--target web` now reflects that the
  first argument is optional.
  [#1599](https://github.com/rustwasm/wasm-bindgen/pull/1599)

* A panic with the futures 0.3 support has been fixed.
  [#1598](https://github.com/rustwasm/wasm-bindgen/pull/1598)

* More slice types are recognized as becoming immutable in some WebIDL methods.
  [#1602](https://github.com/rustwasm/wasm-bindgen/pull/1602)

* The function table is now no longer too aggressively removed.
  [#1606](https://github.com/rustwasm/wasm-bindgen/pull/1606)

--------------------------------------------------------------------------------

## 0.2.46

Released 2019-06-14.

### Added

* Bindings for `Array#flat` and `Array#flatMap` have been added.
  [#1573](https://github.com/rustwasm/wasm-bindgen/pull/1573)

* All `#[wasm_bindgen]` types now `AsRef` to themselves.
  [#1583](https://github.com/rustwasm/wasm-bindgen/pull/1583)

* When using `--target web` the path passed to `init` is no longer required.
  [#1579](https://github.com/rustwasm/wasm-bindgen/pull/1579)

### Fixed

* Some diagnostics related to compiler errors in `#[wasm_bindgen]` have been
  improved.
  [#1550](https://github.com/rustwasm/wasm-bindgen/pull/1550)

* The support for weak references has been updated to the current JS proposal.
  [#1557](https://github.com/rustwasm/wasm-bindgen/pull/1557)

* Documentation and feature gating for web-sys dictionaries has improved.
  [#1572](https://github.com/rustwasm/wasm-bindgen/pull/1572)

* Getter and setter TypeScript has been fixed.
  [#1577](https://github.com/rustwasm/wasm-bindgen/pull/1577)

* The `env_logger` crate and its tree of dependencies is no longer required to
  build `web-sys`.
  [#1586](https://github.com/rustwasm/wasm-bindgen/pull/1586)

--------------------------------------------------------------------------------

## 0.2.45

Released 2019-05-20.

### Fixed

* Using `__wbindgen_cb_forget` on `--target web` has been fixed.
  [#1544](https://github.com/rustwasm/wasm-bindgen/pull/1544)

### Changed

* More whitelists have been added for `web-sys` to use shared slices instead of
  mutable slices.
  [#1539](https://github.com/rustwasm/wasm-bindgen/pull/1539)

--------------------------------------------------------------------------------

## 0.2.44

Released 2019-05-16.

### Added

* Support for exporting "fields" on JS objects wrapping Rust structs which are
  hooked up to getters/setters has been added. This is in addition to `pub`
  struct fields and allows performing more complicated computations in
  getters/setters.
  [#1440](https://github.com/rustwasm/wasm-bindgen/pull/1440)

* Support for futures 0.3 (and `async` / `await` syntax) has been added to the
  `wasm-bindgen-futures` crate.
  [#1507](https://github.com/rustwasm/wasm-bindgen/pull/1507)

* Stacks of imported JS functions that throw and aren't marked `catch` are now
  logged in debug mode.
  [#1466](https://github.com/rustwasm/wasm-bindgen/pull/1466)

* A utility for counting the size of the `anyref` heap has been added.
  [#1521](https://github.com/rustwasm/wasm-bindgen/pull/1521)

* Passing ASCII-only strings to Wasm should now be significantly faster.
  [#1470](https://github.com/rustwasm/wasm-bindgen/pull/1470)

* The `selectionStart` and `selectionEnd` APIs of text areas have been enabled.
  [#1533](https://github.com/rustwasm/wasm-bindgen/pull/1533)

### Changed

* Some more methods in `web-sys` now take immutable slices instead of mutable
  ones.
  [#1508](https://github.com/rustwasm/wasm-bindgen/pull/1508)

* TypeScript bindings for `Option<T>` arguments now use `foo?` where possible.
  [#1483](https://github.com/rustwasm/wasm-bindgen/pull/1483)

### Fixed

* Unnecessary bindings to `__wbindgen_object_drop_ref` have been fixed.
  [#1504](https://github.com/rustwasm/wasm-bindgen/pull/1504)

* Some direct imports have been fixed for `--target web`.
  [#1503](https://github.com/rustwasm/wasm-bindgen/pull/1503)

* Both importing and exporting the same name has been fixed.
  [#1506](https://github.com/rustwasm/wasm-bindgen/pull/1506)

* TypeScript typings for `init` in `--target web` have been fixed.
  [#1520](https://github.com/rustwasm/wasm-bindgen/pull/1520)

* Calling a dropped `Closure` should no longer "segfault" but produce a clear
  error.
  [#1530](https://github.com/rustwasm/wasm-bindgen/pull/1530)

--------------------------------------------------------------------------------

## 0.2.43

Released 2019-04-29.

### Added

* Support for `isize` and `usize` arrays has been added.
  [#1448](https://github.com/rustwasm/wasm-bindgen/pull/1448)

* Support customizing `dyn_ref` and friends via a new `is_type_of` attribute and
  apply it to some `js_sys` bindings.
  [#1405](https://github.com/rustwasm/wasm-bindgen/pull/1405)
  [#1450](https://github.com/rustwasm/wasm-bindgen/pull/1450)
  [#1490](https://github.com/rustwasm/wasm-bindgen/pull/1490)

* A new `skip` attribute to `#[wasm_bindgen]` has been added to skip fields and
  methods when generating bindings.
  [#1410](https://github.com/rustwasm/wasm-bindgen/pull/1410)

* More bindings have been added to `web-sys` for interfaces tagged with
  `[NoInterfaceObject]` in WebIDL. These types always fail `dyn_ref` and friends
  and must be manually casted into.
  [#1449](https://github.com/rustwasm/wasm-bindgen/pull/1449)

* Added `Debug for JsFuture`.
  [#1477](https://github.com/rustwasm/wasm-bindgen/pull/1477)

* Initial bindings for `Atomics` and `SharedArrayBuffer` have been added to
  `js_sys`.
  [#1463](https://github.com/rustwasm/wasm-bindgen/pull/1463)

* Bindings for `Object.fromEntries` has been added to `js_sys`.
  [#1456](https://github.com/rustwasm/wasm-bindgen/pull/1456)

* Tuple structs exported to JS now have indexed struct properties.
  [#1467](https://github.com/rustwasm/wasm-bindgen/pull/1467)

* Binding for `new Function(args, body)` has been added to `js_sys`.
  [#1492](https://github.com/rustwasm/wasm-bindgen/pull/1492)

* Bindings for some variadic functions have been added to `js_sys`.
  [#1491](https://github.com/rustwasm/wasm-bindgen/pull/1491)

### Changed

* Many `js-sys` types have received various tweaks and improvements to ensure
  they're consistent and work similarly to native Rust types.
  [#1447](https://github.com/rustwasm/wasm-bindgen/pull/1447)
  [#1444](https://github.com/rustwasm/wasm-bindgen/pull/1444)
  [#1473](https://github.com/rustwasm/wasm-bindgen/pull/1473)

* Dummy types in `js-sys` only used to namespace methods were removed and now
  modules are used for namespacing instead.
  [#1451](https://github.com/rustwasm/wasm-bindgen/pull/1451)

* Bindings in `web-sys` are formatted by default for ease of usage in IDEs.
  [#1461](https://github.com/rustwasm/wasm-bindgen/pull/1461)

### Fixed

* Documentation for Rust methods now show up in TypeScript as well.
  [#1472](https://github.com/rustwasm/wasm-bindgen/pull/1472)

--------------------------------------------------------------------------------

## 0.2.42

Released 2019-04-11.

### Fixed

* Fixed an issue in Firefox where using `encodeInto` accidentally caused empty
  strings to keep getting passed to Rust.
  [#1434](https://github.com/rustwasm/wasm-bindgen/pull/1434)

--------------------------------------------------------------------------------

## 0.2.41

Released 2019-04-10.

### Added

* Initial support for transitive NPM dependencies has been added.
  [#1305](https://github.com/rustwasm/wasm-bindgen/pull/1305)

* The `constructor` property of `Object` is now bound in `js-sys`.
  [#1403](https://github.com/rustwasm/wasm-bindgen/pull/1403)

* The `Closure` type now always implements `Debug`.
  [#1408](https://github.com/rustwasm/wasm-bindgen/pull/1408)

* Closures which take one `&T` argument are now supported. More implementations
  may be added in the future, but for now it's just one argument closures.
  [#1417](https://github.com/rustwasm/wasm-bindgen/pull/1417)

* The TypeScript bindings for `--web` now expose the `init` function.
  [#1412](https://github.com/rustwasm/wasm-bindgen/pull/1412)

* A `js_sys::JsString::is_valid_utf16` method has been added to handle unpaired
  surrogates in JS strings. Surrounding documentation has also been updated to
  document this potential pitfall.
  [#1416](https://github.com/rustwasm/wasm-bindgen/pull/1416)

* A `wasm_bindgen::function_table()` function has been added to expose the
  `WebAssembly.Table` and get access to it in Wasm code.
  [#1431](https://github.com/rustwasm/wasm-bindgen/pull/1431)

### Fixed

* Reexporting the `wasm_bindgen` macro in crates has been fixed.
  [#1359](https://github.com/rustwasm/wasm-bindgen/pull/1359)

* Returning `u32` to JS has been fixed where large `u32` values would show up in
  JS as large negative numbers.
  [#1401](https://github.com/rustwasm/wasm-bindgen/pull/1401)

* Manual instantiation with `WebAssembly.Module` has been fixed.
  [#1419](https://github.com/rustwasm/wasm-bindgen/pull/1419)

* Error message for non-`Copy` public struct fields has been improved.
  [#1430](https://github.com/rustwasm/wasm-bindgen/pull/1430)

### Changed

* Performance of passing strings to Rust in Node.js has been improved.
  [#1391](https://github.com/rustwasm/wasm-bindgen/pull/1391)

* Performance of `js_sys::try_iter` has been improved.
  [#1393](https://github.com/rustwasm/wasm-bindgen/pull/1393)

* Performance of using `TextEncoder#encodeInto` has been improved.
  [#1414](https://github.com/rustwasm/wasm-bindgen/pull/1414)

--------------------------------------------------------------------------------

## 0.2.40

Released 2019-03-21.

### Added

* TypeScript and JS generation will now attempt to preserve argument names in
  the generated JS where possible.
  [#1344](https://github.com/rustwasm/wasm-bindgen/pull/1344)

* Enable `Option<T>` support for enums defined in WebIDL.
  [#1350](https://github.com/rustwasm/wasm-bindgen/pull/1350)

* Add a `raw_module` attribute to `#[wasm_bindgen]` which is the same as
  `module` except doesn't attempt to recognize `./`, `../`, `or `/` prefixed
  paths.
  [#1353](https://github.com/rustwasm/wasm-bindgen/pull/1353)

* The `wasm-bindgen` CLI flags have now all been renamed under a `--target`
  flag. Instead of `--web` you'll now pass `--target web`, for example. This
  increases consistency between the `wasm-bindgen` and `wasm-pack` CLI.
  [#1369](https://github.com/rustwasm/wasm-bindgen/pull/1369)

### Fixed

* Definitions for `TypedArray` imports of `js-sys` have been unified with a
  macro to improve consistency and fix future bugs.
  [#1371](https://github.com/rustwasm/wasm-bindgen/pull/1371)

* Usage of `--no-modules` in CloudFlare workers should now work by default.
  [#1384](https://github.com/rustwasm/wasm-bindgen/pull/1384)

* A use-after-free when a closure is reinvoked after being destroyed on the Rust
  die has been fixed.
  [#1385](https://github.com/rustwasm/wasm-bindgen/pull/1385)

* A bug causing nondeterministic generation of JS bindings has been fixed.
  [#1383](https://github.com/rustwasm/wasm-bindgen/pull/1383)

--------------------------------------------------------------------------------

## 0.2.39

Released 2018-03-13.

### Added

* Crates can now import locally written JS snippets to get bundled into the
  final output. See [RFC 6] for more details as well as the PR.
  [#1295](https://github.com/rustwasm/wasm-bindgen/pull/1295)

[RFC 6]: https://github.com/rustwasm/rfcs/pull/6

### Changed

* A typo in the return value of `slice` methods on typed arrays in `js-sys` was
  corrected.
  [#1321](https://github.com/rustwasm/wasm-bindgen/pull/1321)

* The directory specified by `--out-dir` is now created if it doesn't exist
  already.
  [#1330](https://github.com/rustwasm/wasm-bindgen/pull/1330)

### Fixed

* A bug where if `nom` was in a crate graph and was compiled with the
  `verbose-errors` feature has been fixed. Previously the `wasm-bindgen-webidl`
  crate wouldn't compile, and now it will.
  [#1338](https://github.com/rustwasm/wasm-bindgen/pull/1338)

--------------------------------------------------------------------------------

## 0.2.38

Released 2019-03-04.

### Added

* Support for `Option<RustStruct>` in `#[wasm_bindgen]` functions has now been
  added.
  [#1275](https://github.com/rustwasm/wasm-bindgen/pull/1275)

* Experimental support for the `anyref` type proposal in WebAssembly has now
  landed and is enabled with `WASM_BINDGEN_ANYREF=1`.
  [#1002](https://github.com/rustwasm/wasm-bindgen/pull/1002)

* Support for the new browser `TextEncode#encodeInto` API has been added.
  [#1279](https://github.com/rustwasm/wasm-bindgen/pull/1279)

* JS doc comments are now added to TypeScript bindings in addition to the JS
  bindings generated.
  [#1302](https://github.com/rustwasm/wasm-bindgen/pull/1302)

* Initial support for `FnOnce` closures has been added to the `Closure` type.
  [#1281](https://github.com/rustwasm/wasm-bindgen/pull/1281)

### Fixed

* Fixed an internal assert tripping when some modules were compiled with LTO.
  [#1274](https://github.com/rustwasm/wasm-bindgen/pull/1274)

* The `Context` type in the `wasm-bindgen-test` crate had its JS name changed to
  avoid conflicts with other crates that have a `Context` type being exported.
  [#1280](https://github.com/rustwasm/wasm-bindgen/pull/1280)

* The headless test runner for Safari on macOS High Sierra has been fixed.
  [#1298](https://github.com/rustwasm/wasm-bindgen/pull/1298)

### Changed

* The `wasm-bindgen` CLI tool now emits the `producers` section again with
  relevant bugs having been fixed in the meantime. The
  `--remove-producers-section` flag can continue to be used to omit emission of
  this section.
  [#1263](https://github.com/rustwasm/wasm-bindgen/pull/1263)

--------------------------------------------------------------------------------

## 0.2.37

Released 2019-02-15.

### Added

* The `HtmlMediaElement` type now exposes a `src_object` getter.
  [#1248](https://github.com/rustwasm/wasm-bindgen/pull/1248).

* The `js_sys::Reflect` type now has specializes getter/setters for `u32` and
  `f64` indices.
  [#1225](https://github.com/rustwasm/wasm-bindgen/pull/1225).

* A `--remove-producers-section` flag has been added to the CLI tool to, well,
  remove the `producers` section from the final Wasm file.
  [#1256](https://github.com/rustwasm/wasm-bindgen/pull/1256).

### Fixed

* The `wasm-bindgen` CLI tool will correctly strip DWARF debug information
  unless `--keep-debug` is passed.
  [#1255](https://github.com/rustwasm/wasm-bindgen/pull/1255).

### Changed

* The `wasm-bindgen` CLI tool no longer emits the `producers` custom section by
  default to work around a [webpack bug]. See
  [#1260](https://github.com/rustwasm/wasm-bindgen/pull/1260).

[webpack bug]: https://github.com/webpack/webpack/pull/8786

--------------------------------------------------------------------------------

## 0.2.36

Released 2019-02-12.

### Fixed

* Fixed a bug where using closures and LTO together caused a panic inside the
  `wasm-bindgen` CLI tool. See
  [#1244](https://github.com/rustwasm/wasm-bindgen/issues/1244).

--------------------------------------------------------------------------------

## 0.2.35

Released 2019-02-12.

### Changed

* `wasm-bindgen` now internally uses the `walrus` crate to perform its
  transformations of the Wasm that rustc/LLVM emits. See
  [#1237](https://github.com/rustwasm/wasm-bindgen/pull/1237).

### Fixed

* When `WebAssembly.instantiateStreaming` fails due to incorrect MIME type,
  *actually* properly recover. See
  [#1243](https://github.com/rustwasm/wasm-bindgen/pull/1243).

--------------------------------------------------------------------------------

## 0.2.34

Released 2019-02-11.

### Added

* Added support for optional `enum`s. See
  [#1214](https://github.com/rustwasm/wasm-bindgen/pull/1214).
* Added the `UnwrapThrowExt<T>` trait, which can enable smaller code sizes for
  panics. See [#1219](https://github.com/rustwasm/wasm-bindgen/pull/1219).

### Fixed

* Some `WebGlRenderingContext` methods are now whitelisted to use shared slices
  instead of exclusive slices. See
  [#1199](https://github.com/rustwasm/wasm-bindgen/pull/1199).
* Fixed TypeScript definitions for optional types. See
  [#1201](https://github.com/rustwasm/wasm-bindgen/pull/1201).
* Quiet clippy warnings inside generated code. See
  [1207](https://github.com/rustwasm/wasm-bindgen/pull/1207).
* Fixed using `cfg_attr` and `wasm_bindgen` together like `#[cfg_attr(...,
  wasm_bindgen)]`. See
  [1208](https://github.com/rustwasm/wasm-bindgen/pull/1208).
* The WebAudio example program was fixed. See
  [#1215](https://github.com/rustwasm/wasm-bindgen/pull/1215).
* Fixed logging HTML in `wasm-bindgen-test`. See
  [#1233](https://github.com/rustwasm/wasm-bindgen/pull/1233).
* When `WebAssembly.instantiateStreaming` fails due to incorrect MIME type,
  properly recover. See
  [#1235](https://github.com/rustwasm/wasm-bindgen/pull/1235).

--------------------------------------------------------------------------------

## 0.2.33

Released 2019-01-18.

### Added

* Improved the `Debug` output of `JsValue`
  [#1161](https://github.com/rustwasm/wasm-bindgen/pull/1161)

* Bindings for `JSON.stringify` and its optional arguments have been added
  [#1190](https://github.com/rustwasm/wasm-bindgen/pull/1190)

### Fixed

* A bug with windows binaries being released has ben resolved.

--------------------------------------------------------------------------------

## 0.2.32

Released 2019-01-16.

### Added

* Added support for Web IDL sequences. This enabled bindings generation for a
  couple more Web APIs. We generate functions for Web APIs that take sequences
  to accept any iterable, and for Web APIs that return sequences, a
  `js_sys::Array` is returned. See
  [#1152](https://github.com/rustwasm/wasm-bindgen/pull/1152) and
  [#1038](https://github.com/rustwasm/wasm-bindgen/issues/1038).
* The `wasm-bindgen-test` test runner will capture `console.debug`,
  `console.info`, and `console.warn` log messages and print them to `stdout`
  now. It already supported `console.log` and `console.error` and continues to
  support them. See
  [#1183](https://github.com/rustwasm/wasm-bindgen/issues/1183) and
  [#1184](https://github.com/rustwasm/wasm-bindgen/pull/1184).
* Added additional `--debug`-only assertions in the emitted JS glue for cases
  where an imported JS function that is not annotated with
  `#[wasm_bindgen(catch)]` throws an exception. This should help catch some bugs
  earlier! See [#1179](https://github.com/rustwasm/wasm-bindgen/pull/1179).

### Fixed

* Fixed a bug where `#[wasm_bindgen_test]` tests would fail in non-headless Web
  browsers if they used `console.log`. See
  [#1167](https://github.com/rustwasm/wasm-bindgen/pull/1167).
* Fixed a bug where returning closures from exported functions sometimes
  resulted in a faulty error. See
  [#1174](https://github.com/rustwasm/wasm-bindgen/issues/1174) and
  [#1175](https://github.com/rustwasm/wasm-bindgen/pull/1175).
* Sometimes our generated TypeScript interface files had syntax errors in them
  (missing semicolons). This has been fixed. See
  [#1181](https://github.com/rustwasm/wasm-bindgen/pull/1181).

--------------------------------------------------------------------------------

## 0.2.31

Released 2019-01-09.

### Added

* A new `spawn_local` function has been added to the `wasm-bindgen-futures`
  crate.
  [#1148](https://github.com/rustwasm/wasm-bindgen/pull/1148)

* Built-in conversions are now available from typed arrays and Rust arrays.
  [#1147](https://github.com/rustwasm/wasm-bindgen/pull/1147)

### Fixed

* Some casing of dictionary properties in WebIDL has been fixed.
  [#1155](https://github.com/rustwasm/wasm-bindgen/pull/1155)

--------------------------------------------------------------------------------

## 0.2.30

Released 2019-01-07.

### Added

* The `wasm-bindgen` CLI now has an `--out-name` argument to name the output
  module.
  [#1084](https://github.com/rustwasm/wasm-bindgen/pull/1084)

* Support for importing the `default` export has been added.
  [#1106](https://github.com/rustwasm/wasm-bindgen/pull/1106)

### Changed

* All `web-sys` methods are now flagged as `structural`, fixing a few bindings.
  [#1117](https://github.com/rustwasm/wasm-bindgen/pull/1117)

### Fixed

* A small bug with LTO and closures has been fixed.
  [#1145](https://github.com/rustwasm/wasm-bindgen/pull/1145)

--------------------------------------------------------------------------------

## 0.2.29

Released 2018-12-04.

### Added

* Add a `#[wasm_bindgen(start)]` attribute to customize the `start` section of
  the Wasm module.
  [#1057](https://github.com/rustwasm/wasm-bindgen/pull/1057)

* Add support for producing the new "producers" section of Wasm binaries
  [#1041](https://github.com/rustwasm/wasm-bindgen/pull/1041)

* Add support a `typescript_custom_section` attribute for producing custom
  typescript abstractions
  [#1048](https://github.com/rustwasm/wasm-bindgen/pull/1048)

* Generate `*.d.ts` files for Wasm files in addition to the JS bindings
  [#1053](https://github.com/rustwasm/wasm-bindgen/pull/1053)

* Add a feature to assert that all attributes in `#[wasm_bindgen]` are used to
  help catch typos and mistakes
  [#1055](https://github.com/rustwasm/wasm-bindgen/pull/1055)

### Changed

* JS glue generation has received a few small optimizations such as removing
  shims and removing object allocations
  [#1033](https://github.com/rustwasm/wasm-bindgen/pull/1033)
  [#1030](https://github.com/rustwasm/wasm-bindgen/pull/1030)

* JS glue now just uses one array of JS objects instead of two
  [#1069](https://github.com/rustwasm/wasm-bindgen/pull/1069)

### Fixed

* Fix a typo in the `--no-modules` generated JS
  [#1045](https://github.com/rustwasm/wasm-bindgen/pull/1045)

--------------------------------------------------------------------------------

## 0.2.28

Released 2018-11-12.

### Added

* The `js_class` support is now supported on exported types to define a
  different class in JS than is named in Rust
  [#1012](https://github.com/rustwasm/wasm-bindgen/pull/1012)

* More WebIDL bindings are exposed with some internal restructuring to ignore
  unimplemented types at a different location
  [#1014](https://github.com/rustwasm/wasm-bindgen/pull/1014)

* All imported types now implement `Deref` to their first `extends` attribute
  (or `JsValue` if one isn't listed). This is intended to greatly improve the
  ergonomics of `web-sys` bindings by allowing easy access to parent class
  methods
  [#1019](https://github.com/rustwasm/wasm-bindgen/pull/1019)

* A new attribute, `final`, can be applied to JS imports. This attribute is
  relatively nuanced and [best explained in documentation][final-dox], but is
  added since `structural` is now the default
  [#1019](https://github.com/rustwasm/wasm-bindgen/pull/1019)

[final-dox]: https://wasm-bindgen.github.io/wasm-bindgen/reference/attributes/on-js-imports/final.html

* A new CLI flag, `--remove-name-section`, can be passed to remove the wasm
  `name` section which contains the names of functions for debugging (typically
  not needed in release mode)
  [#1024](https://github.com/rustwasm/wasm-bindgen/pull/1024)

### Changed

* All imported functions are now `structural` by default. This shouldn't change
  the semantics of imported functions, only how they're invoked in the JS
  function shims that are generated by `wasm-bindgen`. More discussion can be
  founed on [RFC 5] and the PR
  [#1019](https://github.com/rustwasm/wasm-bindgen/pull/1019)

[RFC 5]: https://rustwasm.github.io/rfcs/005-structural-and-deref.html

* JS glue assertions for moved arguments are now only emitted in debug mode,
  which is still off by default
  [#1020](https://github.com/rustwasm/wasm-bindgen/pull/1020)

### Fixed

* Typescript generated bindings now correctly reflect `Option<T>` for more types
  [#1008](https://github.com/rustwasm/wasm-bindgen/pull/1008)

* The JS shim code generation has been optimized for `structural` bindings (now
  the default) to include fewer JS shims and more easily optimizable for JS
  engines
  [#1019](https://github.com/rustwasm/wasm-bindgen/pull/1019)

* Passing a `WebAssembly.Module` to the `--no-modules` constructor has been
  fixed
  [#1025](https://github.com/rustwasm/wasm-bindgen/pull/1025)

--------------------------------------------------------------------------------

## 0.2.27

Released 2018-10-29.

### Fixed

* Fixed an internal panic where the gc passes were being too aggressive
  [#995](https://github.com/rustwasm/wasm-bindgen/pull/995)

--------------------------------------------------------------------------------

## 0.2.26

Released 2018-10-29.

### Added

* The `TypedArray.slice` methods have now been bound in `js-sys`.
  [#956](https://github.com/rustwasm/wasm-bindgen/pull/956)

* The `Debug` and `Clone` traits are now implemented for `js_sys::Promise`.
  [#957](https://github.com/rustwasm/wasm-bindgen/pull/957)

* The `js_sys::DataView` type now exposes overloads to specify endianness.
  [#966](https://github.com/rustwasm/wasm-bindgen/pull/966)

* When using `--no-modules` a `WebAssembly.Module` can now be directly passed
  into the instantiation glue.
  [#969](https://github.com/rustwasm/wasm-bindgen/pull/969)

### Fixed

* The `JsValue` type is no longer considered `Send`.
  [#955](https://github.com/rustwasm/wasm-bindgen/pull/955)

* The generated JS glue is now more robust in the face of missing APIs.
  [#959](https://github.com/rustwasm/wasm-bindgen/pull/959)

* An issue with the latest version of `safaridriver` used to run headless tests
  has been resolved.
  [#991](https://github.com/rustwasm/wasm-bindgen/pull/991)

--------------------------------------------------------------------------------

## 0.2.25

Released 2018-10-10.

### Fixed

* Using `wasm-bindgen` will no longer unconditionally pull in Rust's default
  allocator for Wasm (dlmalloc) regardless if you configured a custom global
  allocator (eg wee_alloc).
  [#947](https://github.com/rustwasm/wasm-bindgen/pull/947)

* Fixed web-sys build on some Windows machines.
  [#943](https://github.com/rustwasm/wasm-bindgen/issues/943)

* Fixed generated ES class bindings to Rust structs that were only referenced
  through struct fields.
  [#948](https://github.com/rustwasm/wasm-bindgen/issues/948)

--------------------------------------------------------------------------------

## 0.2.24

Released 2018-10-05.

### Added

* Constructors for types in `web-sys` should now have better documentation.

* A new `vendor_prefix` attribute in `#[wasm_bindgen]` is supported to bind APIs
  on the web which may have a vendor prefix (like `webkitAudioContext`). This is
  then subsequently used to fix `AudioContext` usage in Safari.

* The `#[wasm_bindgen(extends = Foo)]` attribute now supports full paths, so you
  can also say `#[wasm_bindgen(extends = foo::Bar)]` and such.

### Changed

* The `Closure<T>` type is now optimized when the underlying closure is a ZST.
  The type now no longer allocates memory in this situation.

* The documentation now has a list of caveats for browser support, including how
  `TextEncoder` and `TextDecoder` are not implemented in Edge. If you're using
  webpack there's a listed strategy available, and improvements to the polyfill
  strategy are always welcome!

* The `BaseAudioContext` and `AudioScheduledSourceNode` types in `web-sys` have
  been deprecated as they don't exist in Safari or Edge.

### Fixed

* Fixed the `#[wasm_bindgen_test]`'s error messages in a browser to correctly
  escape HTML-looking output.

* WebIDL Attributes on `Window` are now correctly bound to not go through
  `Window.prototype` which doesn't exist but instead use a `structural`
  definition.

* Fixed a codegen error when the `BorrowMut` trait was in scope.

* Fixed TypeScript generation for constructors of classes, it was accidentally
  producing a syntactially invalid file!

--------------------------------------------------------------------------------

## 0.2.23

Released 2018-09-26.

### Added

* [This is the first release of the `web-sys`
  crate!](https://rustwasm.github.io/2018/09/26/announcing-web-sys.html)

* Added support for unions of interfaces and non-interfaces in the WebIDL
  frontend.

* Added a policy for inclusion of new ECMAScript features in `js-sys`: the
  feature must be in stage 4 or greater for us to support it.

* Added some documentation about size profiling and optimization with
  `wasm-bindgen` to the guide.

* Added the `Clamped<T>` type for generating JavaScript `Uint8ClampedArray`s.

* CI is now running on beta! Can't wait for the `rustc` release trains to roll
  over, so we can run CI on stable too!

* Added the `js_sys::try_iter` function, which checks arbitrary JS values for
  compliance with the JS iteration protocol, and if they are iterable, converts
  them into an iterator over the JS values that they yield.

### Changed

* We now only generate null checks on methods on the JS side when in debug
  mode. For safety we will always null check on the Rust side, however.

* Improved error messages when defining setters that don't start with `set_` and
  don't use `js_name = ...`.

* Improved generated code for classes in a way that avoids an unnecessary
  allocation with static methods that return `Self` but are not the "main"
  constructor.

* **BREAKING:** `js_sys::Reflect` APIs are all fallible now. This is because
  reflecting on `Proxy`s whose trap handlers throw an exception can cause any of
  the reflection APIs to throw. Accordingly, `js_sys` has been bumped from
  `0.2.X` to `0.3.X`.

### Fixed

* The method of ensuring that `__wbindgen_malloc` and `__wbindgen_free` are
  always emitted in the `.wasm` binary, regardless of seeming reachability is
  now zero-overhead.

--------------------------------------------------------------------------------

## 0.2.22

Released 2018-09-21

### Added

* The `IntoIterator` trait is now implemented for JS `Iterator` types
* A number of variadic methods in `js-sys` have had explicit arities added.
* The guide has been improved quite a bit as well as enhanced with more examples
* The `js-sys` crate is now complete! Thanks so much to everyone involved to
  help fill out all the APIs.
* Exported Rust functions with `#[wasm_bindgen]` can now return a `Result` where
  the `Err` payload is raised as an exception in JS.

### Fixed

* An issue with running `wasm-bindgen` on crates that have been compiled with
  LTO has been resolved.

--------------------------------------------------------------------------------

## 0.2.21

Released 2018-09-07

### Added

* Added many more bindings for `WebAssembly` in the `js-sys` crate.

### Fixed

* The "names" section of the Wasm binary is now correctly preserved by
  wasm-bindgen.

--------------------------------------------------------------------------------

## 0.2.20

Released 2018-09-06

### Added

* All of `wasm-bindgen` is configured to compile on stable Rust as of the
  upcoming 1.30.0 release, scheduled for October 25, 2018.
* The underlying `JsValue` of a `Closure<T>` type can now be extracted at any
  time.
* Initial and experimental support was added for modules that have shared memory
  (use atomic instructions).

### Removed

* The `--wasm2asm` flag of `wasm2es6js` was removed because the `wasm2asm` tool
  has been removed from upstream Binaryen. This is replaced with the new
  `wasm2js` tool from Binaryen.

### Fixed

* The "schema" version for wasm-bindgen now changes on all publishes, meaning we
  can't forget to update it. This means that the crate version and CLI version
  must exactly match.
* The `wasm-bindgen` crate now has a `links` key which forbids multiple versions
  of `wasm-bindgen` from being linked into a dependency graph, fixing obscure
  linking errors with a more first-class error message.
* Binary releases for Windows has been fixed.

--------------------------------------------------------------------------------

## 0.2.19 (and 0.2.18)

Released 2018-08-27.

### Added

* Added bindings to `js-sys` for some `WebAssembly` types.
* Added bindings to `js-sys` for some `Intl` types.
* Added bindings to `js-sys` for some `String` methods.
* Added an example of using the WebAudio APIs.
* Added an example of using the `fetch` API.
* Added more `extends` annotations for types in `js-sys`.
* Experimental support for `WeakRef` was added to automatically deallocate Rust
  objects when gc'd.
* Added support for executing `wasm-bindgen` over modules that import their
  memory.
* Added a global `memory()` function in the `wasm-bindgen` crate for accessing
  the JS object that represent wasm's own memory.

### Removed

* Removed `AsMut` implementations for imported objects.

### Fixed

* Fixed the `constructor` and `catch` attributes combined on imported types.
* Fixed importing the same-named static in two modules.

--------------------------------------------------------------------------------

## 0.2.17

Released 2018-08-16.

### Added

* Greatly expanded documentation in the wasm-bindgen guide.
* Added bindings to `js-sys` for `Intl.DateTimeFormat`
* Added a number of `extends` attributes for types in `js-sys`

### Fixed

* Fixed compile on latest nightly with latest `proc-macro2`
* Fixed compilation in some scenarios on Windows with paths in `module` paths

--------------------------------------------------------------------------------

## 0.2.16

Released 2018-08-13.

### Added

* Added the `wasm_bindgen::JsCast` trait, as described in [RFC #2][rfc-2].
* Added [the `#[wasm_bindgen(extends = ...)]` attribute][extends-attr] to
  describe inheritance relationships, as described in [RFC #2][rfc-2].
* Added support for receiving `Option<&T>` parameters from JavaScript in
  exported Rust functions and methods.
* Added support for receiving `Option<u32>` and other option-wrapped scalars.
* Added reference documentation to the guide for every `#[wasm_bindgen]`
  attribute and how it affects the generated bindings.
* Published the `wasm-bindgen-futures` crate for converting between JS
  `Promise`s and Rust `Future`s.

### Changed

* Overhauled the guide's documentation on passing JS closures to Rust, and Rust
  closures to JS.
* Overhauled the guide's documentation on using serde to serialize complex data
  to `JsValue` and deserialize `JsValue`s back into complex data.
* Static methods are now always bound to their JS class, as is required for
  `Promise`'s static methods.

### Removed

* Removed internal usage of `syn`'s `visit-mut` cargo feature, which should
  result in faster build times.

### Fixed

* Various usage errors for the `#[wasm_bindgen]` proc-macro are now properly
  reported with source span information, rather than `panic!()`s inside the
  proc-macro.
* Fixed a bug where taking a struct by reference and returning a slice resulted
  in lexical variable redeclaration errors in the generated JS glue. [#662][]
* The `#[wasm_bindgen(js_class = "....")]` attribute for binding methods to
  renamed imported JS classes now properly works with constructors.

[rfc-2]: https://rustwasm.github.io/rfcs/002-wasm-bindgen-inheritance-casting.html
[extends-attr]: https://wasm-bindgen.github.io/wasm-bindgen/reference/attributes/on-js-imports/extends.html
[#662]: https://github.com/rustwasm/wasm-bindgen/pull/662

--------------------------------------------------------------------------------

## 0.2.15

Released 2018-07-26.

### Fixed

* Fixed `wasm-bindgen` CLI version mismatch checks that got broken in the last
  point release.

--------------------------------------------------------------------------------

## 0.2.14

Released 2018-07-25.

### Fixed

* Fixed compilation errors on targets that use
  Mach-O. [#545](https://github.com/rustwasm/wasm-bindgen/issues/545)

--------------------------------------------------------------------------------

## 0.2.13

Released 2018-07-22.

### Added

* Support the `#[wasm_bindgen(js_name = foo)]` attribute on exported functions
  and methods to allow renaming an export to JS. This allows JS to call it by
  one name and Rust to call it by another, for example using `camelCase` in JS
  and `snake_case` in Rust

### Fixed

* Compilation with the latest nightly compiler has been fixed (nightlies on and
  after 2018-07-21)

--------------------------------------------------------------------------------

## 0.2.12

Released 2018-07-19.

This release is mostly internal refactorings and minor improvements to the
existing crates and functionality, but the bigs news is an upcoming `js-sys` and
`web-sys` set of crates. The `js-sys` crate will expose [all global JS
bindings][js-all] and the `web-sys` crate will be generated from WebIDL to
expose all APIs browsers have. More info on this soon!

[js-all]: https://github.com/rustwasm/wasm-bindgen/issues/275

### Added

* Support for `Option<T>` was added where `T` can be a number of slices or
  imported types.
* Comments in Rust are now preserved in generated JS bindings, as well as
  comments being generated to indicate the types of arguments/return values.
* The online documentation has been reorganized [into a book][book].
* The generated JS is now formatted better by default for readability.
* A `--keep-debug` flag has been added to the CLI to retain debug sections by
  default. This happens by default when `--debug` is passed.

[book]: https://wasm-bindgen.github.io/wasm-bindgen/

### Fixed

* Compilation with the latest nightly compiler has been fixed (nightlies on and
  after 2018-07-19)
* Declarations of an imported function in multiple crates have been fixed to not
  conflict.
* Compilation with `#![deny(missing_docs)]` has been fixed.

--------------------------------------------------------------------------------

## 0.2.11

Released 2018-05-24.

--------------------------------------------------------------------------------

## 0.2.10

Released 2018-05-17.

--------------------------------------------------------------------------------

## 0.2.9

Released 2018-05-11.
