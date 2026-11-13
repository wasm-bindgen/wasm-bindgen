# `experimental_generic_mono`

> **⚠️ Experimental.** This attribute is experimental and its behaviour may
> change, or it may be removed, in any release. The set of supported signature
> shapes in particular is expected to grow, and the internal names of the
> generated JS bindings (`__wbindgen_generic_N`) are not stable. The
> type-erasure path described in
> [Working with wasm-bindgen Generics](../../working-with-generics.md) is the
> supported way to write a generic import.

By default a generic imported function has its type parameters **erased**: every
`T` is passed across the ABI as a `JsValue`, and the single JS binding that is
generated works for all instantiations. That is described in
[Working with wasm-bindgen Generics](../../working-with-generics.md), and it is
why `T` normally has to be a JS type (`JsGeneric`) rather than a Rust one.

`experimental_generic_mono` opts a single import out of erasure. Instead of one erased
binding, `wasm-bindgen` generates **one binding per monomorphisation**, each with
its own descriptor, so arguments and return values are marshalled at their
concrete types:

```rust
use wasm_bindgen::convert::IntoWasmAbi;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, experimental_generic_mono)]
    fn log<T: IntoWasmAbi>(value: T);
}

log(42u32);        // crosses as a number
log("hello");      // crosses as a string
log(true);         // crosses as a boolean
```

Each of those three calls gets its own JS shim. Because nothing is boxed into a
`JsValue`, `T` can be an ordinary Rust type — `u32`, `f64`, `bool`, `String` —
which the erasure path does not allow.

## When to use it

Reach for `experimental_generic_mono` when you want one Rust signature to serve several
*Rust* types and you care about how they marshal. Reach for the default erasure
path when you are modelling a JS generic *container* (`Array<T>`, `Promise<T>`)
and want a single binding shared by every element type.

Note that this is a choice about the *element* marshalling, not about whether the
class itself may be generic: `experimental_generic_mono` does support a generic imported
type, including as a method receiver or constructor return
(see [Class-level generics](#class-level-generics)). The question is whether you
want one shim per element type (`experimental_generic_mono`) or one shim for all of them
(erasure).

The trade-off is code size: one JS shim and one descriptor per instantiation. A
generic import instantiated at a dozen types produces a dozen shims, so prefer
erasure when the concrete marshalling does not matter.

## ABI bounds

Because each type parameter crosses the ABI as itself, the conversion traits it
needs are part of the import's contract, and must be declared on the import
like any other bound. They are not added implicitly, so the declaration shows
everything a caller has to satisfy:

| position | bound |
|---|---|
| argument `T` | `T: IntoWasmAbi` |
| argument `&T` | `T: RefIntoWasmAbi` |
| argument `Option<&T>` | `T: MaybeRefIntoWasmAbi` |
| argument `&[T]` or `Option<&[T]>` | `T: RefIntoWasmAbi` |
| argument `Vec<T>` or `Option<Vec<T>>` | `T: IntoWasmAbi` |
| return `T` | `T: FromWasmAbi` |
| `async` return `T` | `T: FromWasmAbi + 'static` |
| callback argument `A` (`&dyn Fn(A)`) | `A: FromWasmAbi` |
| callback return `R` (`&dyn Fn() -> R`) | `R: IntoWasmAbi` |

These traits live in `wasm_bindgen::convert`. `WasmDescribe` is a supertrait of
`IntoWasmAbi` and `FromWasmAbi`, so it never needs stating. `RefIntoWasmAbi`
holds for every type whose shared references cross the ABI, and is the bound
generic callers forward for a `&T` argument. A trait whose supertraits include
the right ABI trait satisfies the bound too, as with
[`JsStringLike`](#string-bounds).

The bound is on the type in that position, so a compound type is bounded as a
whole, such as `Option<T>: IntoWasmAbi` or `Vec<T>: IntoWasmAbi`. A callback
return is bounded by `ReturnWasmAbi`, which `IntoWasmAbi` implies for a bare
`R`, so a `Result` callback return is written
`Result<R, JsValue>: ReturnWasmAbi`. A position
whose type marshals for every `T`, like `&Holder<T>` for an imported type
`Holder<T>`, needs no bound.

A missing bound is reported by rustc at the position in the declaration that
needs it. For a bare type parameter rustc suggests the exact restriction. For
other predicates it suggests a `where` clause.

## Trait bounds

Bounds you declare are part of the import's contract. They are carried through to
the generated wrapper, so callers must satisfy them, and they also reach the
generated shim — which means a shim signature may project an associated type off
a bounded parameter. Inline bounds, `where` predicates, and higher-ranked
predicates all work:

```rust
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(experimental_generic_mono)]
    fn sum_items<T>(items: T) -> f64
    where
        T: IntoIterator<Item = u32> + IntoWasmAbi;

    #[wasm_bindgen(experimental_generic_mono)]
    fn double<T>(value: T) -> T
    where
        for<'a> &'a T: core::ops::Add<&'a T, Output = T>,
        T: IntoWasmAbi + FromWasmAbi;
}
```

Note that a bound only constrains which types the import can be *called* with; it
cannot make a type marshallable. Combining a higher-ranked bound with a `&T`
argument is a common way to write a declaration that does not accept the types
it was written for: `&T` additionally requires `T: RefIntoWasmAbi`. A bound such
as `for<'a> &'a T: IntoIterator<Item = &'a u32>` admits a `HashSet<u32>`, which
has no borrowed ABI and so can't be passed. A `Vec<u32>` satisfies both and
crosses as a copy; take a `&[u32]` argument to pass a view instead. See
[Note on `&T` arguments](#note-on-t-arguments).

A parameter only ever named behind a reference may be relaxed with `?Sized`,
as in `HashMap::get`:

```rust
#[wasm_bindgen]
extern "C" {
    type Map<K, V>;

    #[wasm_bindgen(method, experimental_generic_mono)]
    fn has<K, V, Q>(this: &Map<K, V>, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: ?Sized + RefIntoWasmAbi;
}
```

`T: ?Sized` is still reported as `unsupported in wasm-bindgen generics` on an
erased generic.

### String bounds

For imports that take a JS string, the experimental
`wasm_bindgen::JsStringLike` marker trait names the set of string shapes
directly:

```rust
use wasm_bindgen::JsStringLike;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(experimental_generic_mono)]
    fn set_title<T: JsStringLike>(title: T);
}
```

`JsStringLike` is implemented for `String`, `&str`, `&String`, `&Box<str>`,
`&Cow<str>`, `js_sys::JsString` and `&js_sys::JsString`, so a caller can pass
whichever it already holds and each monomorphisation crosses at that shape's
native wire format — UTF-8 buffers for the Rust strings, a handle for
`JsString` — all arriving in JS as a string value. Optional positions
(`Option<T>`, `Nullable<T>`) and slices (`&[T]`, arriving as an `Array` of
strings) work under the same bound, since the trait carries
`NullableIntoWasmAbi` and `RefIntoWasmAbi` as supertraits. So a plain Rust
function bounded by `JsStringLike` alone can forward a `&[T]` to such an
import. The trait is
sealed to exactly these string shapes. Like
`experimental_generic_mono` itself, the trait is experimental and may change
as the feature stabilizes.

### Primitive union bounds

`js-sys` provides experimental marker traits for every union of two or more
of the TypeScript primitives `bigint`, `boolean`, `number`, and `string`, plus
`PropertyKey` for `number | string | symbol`. The union trait names list the members alphabetically, separated by `Or`, and
end in `Like`. For example, `JsNumberOrStringLike` represents
`number | string`:

```rust
use js_sys::JsNumberOrStringLike;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(experimental_generic_mono)]
    fn set_value<T: JsNumberOrStringLike>(value: T);
}

set_value(42u32);
set_value("forty-two");
```

These traits are parameter allowlists, not runtime union values. Each call is
still monomorphised at its concrete Rust type and receives that type's normal
descriptor and ABI. The marker bound itself is not emitted as a TypeScript
union descriptor.

The member categories accept the following Rust representations:

| TypeScript primitive | Rust parameter types |
|----------------------|----------------------|
| `bigint` | `i64`, `u64`, `i128`, `u128`, `js_sys::BigInt`, `&js_sys::BigInt` |
| `boolean` | `bool`, `js_sys::Boolean`, `&js_sys::Boolean` |
| `number` | `i8`, `u8`, `i16`, `u16`, `i32`, `u32`, `isize`, `usize`, `f32`, `f64`, `js_sys::Number`, `&js_sys::Number` |
| `string` | `String`, `&str`, `&String`, `&Box<str>`, `&Cow<str>`, `js_sys::JsString`, `&js_sys::JsString` (the `wasm_bindgen::JsStringLike` types) |
| `symbol` (`PropertyKey` only) | `js_sys::Symbol`, `&js_sys::Symbol` |

`char` is not `JsStringLike` and is therefore not a member of these unions.

Narrower unions widen to larger unions. Generic Rust code with a
`T: JsNumberOrStringLike` bound can therefore pass `T` to a parameter bounded
by `JsBooleanOrNumberOrStringLike`, just as `number | string` is assignable to
`boolean | number | string` in TypeScript. `JsNumberOrStringLike` also widens
to `PropertyKey`.

`Option<T>`, `Nullable<T>` and `Nullable<Option<T>>` positions work under the
union bound alone: the traits carry `NullableIntoWasmAbi`, whose
`MaybeIntoWasmAbi` supertrait is what `Option<T>` converts through, so each
member crosses at its own optional ABI.

There are 12 traits in total: the 11 combinations of at least two of the four
categories with a Rust-native ABI representation, plus `PropertyKey`. `symbol`
has no native representation (`js_sys::Symbol` crosses the boundary as an
ordinary JS handle), so other unions containing `symbol` are better expressed
as a separate `&Symbol` overload. There are no singleton traits; use
`JsStringLike` for a string-only parameter and concrete bounds or types for the
other singleton cases. Like `experimental_generic_mono`, the union traits may
change or be removed while the feature evolves.

### Buffer source bounds

`js_sys::BufferSourceLike` is TypeScript's `BufferSource`
(`ArrayBuffer | ArrayBufferView`) as an argument bound. Each form crosses as
itself: `&[u8]` as a view of Wasm memory, `Vec<u8>` as a copy, and an
`ArrayBuffer`, `DataView` or typed array, owned or borrowed, as that handle:

```rust
use js_sys::BufferSourceLike;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(experimental_generic_mono)]
    fn write(chunk: impl BufferSourceLike);
}

write(&bytes[..]);
write(&array_buffer);
```

`Option<impl BufferSourceLike>` works under the same bound.

### Typed array bounds

A parameter declared as one typed array, such as TypeScript's `Uint8Array`,
needs a narrower bound than `BufferSourceLike`, which also takes an
`ArrayBuffer`, a `DataView` and every other typed array. `js-sys` provides
one per typed array, named after it. `js_sys::Uint8ArrayLike` takes the
`Uint8Array` handle, owned or borrowed, a `&[u8]` as a view of Wasm memory
and a `Vec<u8>` as a copy, each arriving in JS as a `Uint8Array`:

```rust
use js_sys::Uint8ArrayLike;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(experimental_generic_mono)]
    fn send(data: impl Uint8ArrayLike);
}

send(&bytes[..]);
send(&uint8_array);
```

Each trait takes its handle, and the slice and `Vec` of the one element type
that crosses as that array:

| trait | Rust element type |
|-------|-------------------|
| `Int8ArrayLike` | `i8` |
| `Int16ArrayLike` | `i16` |
| `Int32ArrayLike` | `i32` |
| `Uint8ArrayLike` | `u8` |
| `Uint8ClampedArrayLike` | none |
| `Uint16ArrayLike` | `u16` |
| `Uint32ArrayLike` | `u32` |
| `Float16ArrayLike` | none |
| `Float32ArrayLike` | `f32` |
| `Float64ArrayLike` | `f64` |
| `BigInt64ArrayLike` | `i64` |
| `BigUint64ArrayLike` | `u64` |

`Uint8ClampedArrayLike` and `Float16ArrayLike` take the handle alone. A
`&[u8]` arrives as a `Uint8Array`, and `Clamped<&[u8]>`, which does arrive
as a `Uint8ClampedArray`, has no optional form for the `Option` position the
bound covers. No Rust number is a `Float16Array` element.

`Option<impl Uint8ArrayLike>` works as it does under `BufferSourceLike`.

## One binding per wire format

An owned argument whose borrowed form crosses identically is passed borrowed,
and dropped in Rust once the call returns. `String` crosses as a `&str`,
`Option<String>` as an `Option<&str>`, and `JsValue` or an imported type as
its handle, so `log("a")`, `log(&s)` and `log(s)` share one binding, as do
`log(js_string)` and `log(&js_string)`. An owned string is freed in Rust
rather than in a JS `finally`.

Instantiations that differ only in a JS handle's TypeScript type, such as two
imported types, share one binding too.

The generated bindings carry a `// generic import` comment naming the
instantiation only under `--keep-debug`.

## `impl Trait` arguments

Argument-position `impl Trait` is supported. It is desugared into a synthesized
named type parameter with the same bound before any other codegen runs, so it
is monomorphised exactly like a type parameter you named yourself — the two are
interchangeable:

```rust
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, experimental_generic_mono)]
    fn log(value: impl core::fmt::Debug + IntoWasmAbi);
}

log(42u32);
log("hello");
```

is equivalent to writing `fn log<T: core::fmt::Debug + IntoWasmAbi>(value: T)`. This also
means a function can have a type parameter without appearing to: `impl Trait`
counts towards the "at least one type parameter" requirement even though it
never appears in the function's own generic parameter list.

The public wrapper keeps the `impl Trait` in its signature, so, as for any Rust
function, it does not count in a turbofish:

```rust
#[wasm_bindgen]
extern "C" {
    type Storage;

    #[wasm_bindgen(method, experimental_generic_mono)]
    fn get<T: FromWasmAbi>(this: &Storage, key: impl JsStringLike) -> T;
}

let value = storage.get::<JsValue>("key");
```

`impl Trait` can be mixed with named type parameters, nested inside another
type (`Option<impl Trait>`), and repeated — each occurrence gets its own
synthesized parameter:

```rust
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(experimental_generic_mono)]
    fn mix<T: IntoWasmAbi>(label: T, value: Option<impl Clone + MaybeIntoWasmAbi>);
}
```

A synthesized parameter has no name to bound its containing type by, so a
nested `impl Trait` carries whatever bound makes the container marshal:
`MaybeIntoWasmAbi` for `Option`, or `IntoWasmAbi` for `Vec`.

Bounds on a synthesized parameter are enforced exactly as if you had written
them out by hand: a caller that violates one gets a diagnostic pointing at the
`impl Trait` in the declaration, the same as it would for an explicit bound.

## Lifetime parameters

Lifetime parameters on the function are supported, including lifetime bounds
(`T: 'a`) and lifetime-outlives predicates (`'a: 'b`):

```rust
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(experimental_generic_mono)]
    fn log_ref<'a, T: RefIntoWasmAbi>(value: &'a T);
}
```

A lifetime on a method's receiver works too, and ties the borrow of the
receiver to the rest of the call:

```rust
#[wasm_bindgen]
extern "C" {
    type Widget;

    #[wasm_bindgen(method, experimental_generic_mono)]
    fn set<'a, T: RefIntoWasmAbi>(this: &'a Widget, value: &'a T);
}
```

Lifetimes carry no runtime information — they are erased before values cross
the wasm ABI — so this imposes no restriction beyond what plain Rust already
requires of the signature. A lifetime belonging to the **class** itself works
too; see [Class-level generics](#class-level-generics).

## Class-level generics

A *class-level* generic is a type or lifetime parameter of the function that
also parameterises the receiver/return **class** type itself, rather than only
appearing in an ordinary argument or return position. This is the shape used
throughout `js-sys` (`Array<T>`, `Map<K, V>`, `Promise<T>`, ...): the imported
*type* is declared with its own generic parameter, and a method, constructor,
or static method that returns the class ties one of its own generics to it:

```rust
#[wasm_bindgen]
extern "C" {
    type Holder<T>;

    #[wasm_bindgen(constructor, experimental_generic_mono)]
    fn new<T: IntoWasmAbi>(value: T) -> Holder<T>;

    #[wasm_bindgen(method, experimental_generic_mono)]
    fn get<T: FromWasmAbi>(this: &Holder<T>) -> T;
}

let holder = Holder::new(42u32);
let value: u32 = holder.get();
```

The function's own type parameter that the class type's argument list uses
(`T` in `Holder<T>` above) is *hoisted* off the wrapper function's own
parameter list and onto the generated `impl` block's header instead — the
`impl` above the constructor and `get` becomes `impl<T> Holder<T>`, rather
than a bare `impl Holder`. A function parameter that is not part of the class's
own argument list (an ordinary, non-hoisted type parameter, or one used only in
an argument/return position) stays on the function as usual, so the two kinds
compose in a single signature. Bounds on a hoisted parameter, including its ABI
bound, move onto the `impl` header with it:

```rust
#[wasm_bindgen]
extern "C" {
    type Holder<T>;

    // `T` is hoisted (it parameterises the receiver); `U` stays on `combine`.
    #[wasm_bindgen(method, experimental_generic_mono)]
    fn combine<T, U: IntoWasmAbi>(this: &Holder<T>, other: U);
}
```

A lifetime belonging to the class works the same way, on its own or alongside a
hoisted type parameter:

```rust
#[wasm_bindgen]
extern "C" {
    type LifetimeHolder<'a>;

    #[wasm_bindgen(method, experimental_generic_mono)]
    fn get<'a, T: FromWasmAbi>(this: &'a LifetimeHolder<'a>) -> T;

    type LtHolder<'a, T>;

    #[wasm_bindgen(method, experimental_generic_mono, js_name = get)]
    fn lt_get<'a, T: FromWasmAbi>(this: &'a LtHolder<'a, T>) -> T;
}
```

This composes with the constructor and self-returning static method (e.g.
`static_method_of = Holder`) shapes the same way it composes with an ordinary
instance method, mirroring how `Array::new`/`Array::of` return `Array<T>` in
`js-sys`.

A static method that is *not* the constructor and does not return the class is
not tied to the class's parameters at all, so it binds against the class's own
parameter defaults, exactly as it does on the erasure path.

### What can be hoisted

The function's generics are *hoisted* onto the generated `impl` block's own
header, so each generic argument of the class type has to be something that
header can name and that the self type can then determine. Each argument may
be:

* a generic parameter of the function, either bare (`&Holder<T>`) or composed in
  a way that still determines it (`&Holder<Option<T>>`);
* a lifetime parameter of the function (`&'a Holder<'a, T>`);
* concrete (`&Holder<u32>`). There is nothing to hoist for it — it is re-emitted
  as written, so the method lands on `impl Holder<u32>` and exists only for that
  instantiation of the class.

These mix freely within one argument list: `&Pair<u32, T>` gives
`impl<T> Pair<u32, T>`.

The following are rejected up front, rather than left to fail as a confusing
rustc error against generated code:

* **An impl class argument that mentions a parameter without determining it**
  (`&Holder<T::Assoc>`, or `static_method_of = Holder<T::Assoc>`). Hoisting `T`
  would leave it unconstrained by the self type.
* **An elided lifetime argument** (`&Holder<'_, T>`), which cannot be declared
  on the generated `impl` header. A concrete `'static` lifetime is supported;
  name any other lifetime as a parameter of the function instead
  (`fn f<'a, T>(this: &'a Holder<'a, T>)`).

A constructor or inferred self-returning static method whose return is
`Holder<T::Assoc>` is not rejected. Its return arguments cannot determine `T`,
so the method remains on the imported class's default specialization instead
of being hoisted.

## Callback arguments

A top-level raw `&dyn Fn(...)` or `&mut dyn FnMut(...)` callback may use type
parameters in its own inputs and return type. This is the shape used by typed
`js-sys` APIs such as `Array::map`:

```rust
#[wasm_bindgen]
extern "C" {
    type Array<T>;

    #[wasm_bindgen(method, experimental_generic_mono)]
    fn map<T, U>(
        this: &Array<T>,
        callback: &mut dyn FnMut(T, u32, Array<T>) -> U,
    ) -> Array<U>
    where
        T: FromWasmAbi,
        U: IntoWasmAbi;
}
```

The public wrapper accepts an ordinary Rust closure through `impl Fn` or
`impl FnMut`, as on the non-generic import path. Each monomorphization describes
the callback's concrete ABI argument and return types.

Generic callback inputs and returns must be owned types. Borrowed forms such as
`FnMut(&T)` and higher-ranked forms such as `for<'a> FnMut(&'a T)` are rejected.
The callback must also be the top-level argument shape shown above; callback
trait objects nested in another type do not receive this lowering.

## Other attributes

`experimental_generic_mono` composes with the usual import attributes —
`method`, `static_method_of`, `constructor`, `getter`, `setter`,
`structural`, `final`, `indexing_getter`, `indexing_setter`,
`indexing_deleter`, `js_namespace`, `js_name`, `catch`, `variadic`, and the
[`slice` and `vec` modes](slice.md) — and the resulting JS binding is shaped
exactly as it would be for the equivalent non-generic import.

At each instantiation, a slice argument (`&[T]` or `Option<&[T]>`) whose
element is a type parameter crosses exactly as the concrete slice would. A
numeric element arrives as a typed-array view, or as its `slice` mode
selects; any other element, `String` included, arrives as a fresh `Array`.
So one attribute on an `extern "C"` block covers generic and concrete
imports alike.

The two that do *not* compose are `assert_no_shim` and `reexport`; both are
rejected, see [Unsupported shapes](#unsupported-shapes).

`async` is supported, and returns a future in the usual way:

```rust
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(experimental_generic_mono)]
    async fn round_trip<T: IntoWasmAbi + FromWasmAbi + 'static>(value: T) -> T;
}
```

## Applying it to a whole block

`experimental_generic_mono` can also go on the `extern "C"` block, which every function in
the block then inherits:

```rust
#[wasm_bindgen(experimental_generic_mono)]
extern "C" {
    fn log_one<T: IntoWasmAbi>(x: T);
    fn log_two<T: IntoWasmAbi + FromWasmAbi>(a: u32, b: T) -> T;
}
```

The block flag only applies where it can: the per-monomorphisation path needs at
least one type parameter, so a non-generic import in the block is left alone and
binds through the ordinary single shim. A block can therefore mix the two freely:

```rust
#[wasm_bindgen(experimental_generic_mono)]
extern "C" {
    fn log_generic<T: IntoWasmAbi>(x: T); // per-monomorphisation
    fn log_u32(x: u32);      // ordinary import, unaffected
}
```

Writing `experimental_generic_mono` directly on a non-generic function is still an error,
since there you asked for something that cannot be done.

## Unsupported shapes

These are rejected at compile time with a diagnostic pointing at the offending
declaration. Each generally keeps working on the type-erasure path, so the fix is
usually to drop `experimental_generic_mono`:

* **A mutable reference to a type parameter** (`&mut T`, `&mut [T]`, or any
  other `&mut` whose referent mentions a type parameter), and a reference to
  a type parameter **nested inside another type** (e.g. `(T, &T)`). A bare
  `&T` and `Option<&T>` *are* supported, slices are supported, `Option<&[T]>` included, since
  a slice crosses by its element's ABI rather than as a nested reference,
  and mutable references to *concrete* types (e.g.
  `&mut [u16]`, `&mut dyn FnMut(u32)`) bind exactly as they do on the
  non-generic import path — the restriction is only about references to type
  parameters. Top-level callbacks whose owned input or return types are generic
  are supported separately as described in [Callback arguments](#callback-arguments).
* **Borrowed or higher-ranked generic callback inputs and returns**
  (`FnMut(&T)`, `for<'a> FnMut(&'a T)`).
* **Returning a reference.**
* **A bare type parameter, or a reference to one (`&T`), as the `variadic`
  argument**, since it may monomorphise to a scalar, which is not spreadable.
* **A type parameter in the error position of a `catch` import**
  (`Result<T, E>` with generic `E`): only the `Ok` type is monomorphised, and the
  error type is always `JsValue`.
* **`reexport`**, which has no well-defined target when one binding is
  manufactured per monomorphisation.
* **`assert_no_shim`**, which asserts that no shim function is generated for the
  import. Per-monomorphisation codegen can never satisfy that, because it
  manufactures one shim per instantiation by construction, so the combination is
  rejected rather than silently ignored.
* **An argument whose pattern is not a plain name or `_`** (for example a tuple
  pattern such as `fn f<T>((a, b): (u32, u32), x: T)`), reported as
  `unsupported pattern in experimental_generic_mono imported function`. The generated
  per-monomorphisation shim has to forward each argument by name, so it needs a
  binding it can name. Give the argument a single identifier instead.

**Const generic parameters** are also rejected, but not by `experimental_generic_mono`:
`wasm-bindgen` does not support them on *any* generic import, erased or not, and
reports `unsupported in wasm-bindgen generics`. Dropping `experimental_generic_mono` will
not help.

**Type-parameter defaults** (`fn f<T = JsValue>(x: T)`) are rejected with
`defaults for generic parameters are not allowed here` — the same diagnostic
rustc gives for a default on any ordinary function. On the erasure path a default
is meaningful, because it picks the single concrete type the one shared binding is
generated for; under `experimental_generic_mono` there is no single instantiation to pick,
since every instantiation gets its own shim. The error is reported by
`wasm-bindgen` rather than rustc only because nothing of the original signature
survives macro expansion, so rustc's own deny-by-default
`invalid_type_param_default` lint never sees it. Drop the default, or use the
erasure path if you wanted it to mean something.

### Colliding imports

Everything above is reported by the macro, at compile time. One failure is
reported later, by the `wasm-bindgen` CLI, because it cannot be detected until
the whole module is linked: two `experimental_generic_mono` imports that agree on every
input to the shim key and differ *only* in an attribute that the key does not
hash.

A monomorphisation records only a shim key, which is a hash over the Rust
function name, the `js_name` (when one is given), the `js_namespace`, the
signature tokens, the `module`, and any `cfg` attributes. It does *not* cover
`catch`, `variadic`, the `slice` and `vec` modes, `structural`/`final`, or the
getter/setter accessor kind. Two imports differing only in one of those claim
the same key, and the CLI cannot tell which binding a given instantiation meant.
Rather than silently binding one of them, which would mis-bind every
monomorphisation of the other, it fails with an error naming both JS targets.

To fix it, make the two distinguishable on the Rust side: rename one of the Rust
functions, adding `js_name` to keep the JS-visible name unchanged, or give them
different signatures.

## Note on `&T` arguments

A bare `&T` argument is supported, declared with the bound
`T: RefIntoWasmAbi`. It holds for `JsValue` and JS handle types, which cross as
the handle, for `bool`, `char` and every number, which cross as the value, for
`String`, `str`, `Box<str>` and `Cow<str>`, which cross as a string, and for
`Option<T>` or `Nullable<T>` of any of them. It also holds for a `Vec<T>` or
`Box<[T]>` of these, and for a reference to one (`T = &str`, `T = &[u8]`),
which is lent as itself; a sequence of numbers behind the `&T` reaches JS as
a copy. Passing `&SomeStruct` for a plain Rust struct is rejected, since
there is no `&T` ABI representation for it; take the value by value, or pass
a JS type.

An `Option<&T>` argument is declared with the bound `T: MaybeRefIntoWasmAbi`
and crosses as the `Option<T>` of that type would. The bound holds for every
`T` with `for<'a> Option<&'a T>: IntoWasmAbi`, and covers a `&T` argument too.
`T` may itself be an `Option<U>`: JS has one empty value, so `Some(&None)` and
`None` both arrive as `undefined`.
