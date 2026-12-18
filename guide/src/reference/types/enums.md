# Exported Rust Enums

Rust enums can be exported to JavaScript in different forms depending on their structure.

## Numeric Enums

C-style enums (enums without associated data) are exported as JavaScript objects with numeric values.

### Basic Usage

```rust
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub enum Color {
    Red,
    Green,
    Blue,
}

#[wasm_bindgen]
pub fn cycle_color(color: Color) -> Color {
    match color {
        Color::Red => Color::Green,
        Color::Green => Color::Blue,
        Color::Blue => Color::Red,
    }
}
```

In JavaScript:

```js
import { Color, cycle_color } from './my_module';

console.log(Color.Red);    // 0
console.log(Color.Green);  // 1
console.log(Color.Blue);   // 2

const next = cycle_color(Color.Red);
console.log(next === Color.Green); // true
```

### Custom Discriminant Values

You can specify custom numeric values for enum variants:

```rust
#[wasm_bindgen]
pub enum HttpStatus {
    Ok = 200,
    NotFound = 404,
    InternalError = 500,
}
```

In JavaScript:

```js
console.log(HttpStatus.Ok);            // 200
console.log(HttpStatus.NotFound);      // 404
console.log(HttpStatus.InternalError); // 500
```

### String Discriminants

Enums can also use string values as discriminants:

```rust
#[wasm_bindgen]
pub enum Theme {
    Light = "light",
    Dark = "dark",
    Auto = "auto",
}
```

In JavaScript:

```js
console.log(Theme.Light); // "light"
console.log(Theme.Dark);  // "dark"
console.log(Theme.Auto);  // "auto"
```

String enums implement `TryFromJsValue`, accepting only their listed values,
so they can be converted from a `JsValue` and used as dynamic-union payloads.

### Boolean and Number Literals

A variant of a string enum may also stand for a boolean or a number literal,
so that the enum is a closed set of JS literals of any of the three kinds:

```rust
#[wasm_bindgen]
pub enum Mode {
    True = true,
    X = "x",
    Y = "y",
}

#[wasm_bindgen]
pub enum Digits {
    Auto = "auto",
    Zero = 0,
    One = 1,
    NegOne = -1,
    Half = 0.5,
}
```

produces the TypeScript types

```typescript
export type Mode = true | "x" | "y";
export type Digits = "auto" | 0 | 1 | -1 | 0.5;
```

A variant crosses to JS as its literal, and a JS value is the variant whose
literal it is strictly equal to, exactly as for strings: `false`, `"true"`
and `1` are no `Mode`.

An enum takes this form when at least one of its variants has a string or a
boolean value. An enum whose values are all integers remains a
[numeric enum](#numeric-enums), which is why a number can only be written
beside a string or a boolean, or beside a tuple variant in a
[dynamic union](#dynamic-unions). A number is an integer in JS's safe integer
range or a finite float, and no two variants may share a literal (`1` and
`1.0` are the same number, and so are `0` and `-0`).

`from_js_value` and `From<Enum> for JsValue` convert every such enum; the
private `from_str` and `to_str` helpers are only generated for enums whose
values are all strings.


## Dynamic Unions

A `#[wasm_bindgen]` enum that mixes literal variants (strings, booleans and
numbers) with single-field tuple variants is exported as an untagged
TypeScript union. Discrimination is
*dynamic* — performed at the JS↔Rust boundary by inspecting the runtime value
of each candidate variant in declaration order.

For example:

```rust
#[wasm_bindgen]
pub struct Foo { /* ... */ }

#[wasm_bindgen]
pub enum ApiResult {
    Success = "success",
    Failure = "failure",
    Data(String),
    Foo(Foo),
}
```

produces the TypeScript type

```typescript
export type ApiResult = "success" | "failure" | string | Foo;
```

When a value crosses from JS into Rust, the literal variants are checked
first, with one read of the value per kind of literal, before any
tuple-variant dispatch. A value like `"success"` therefore always wins
against a generic `Data(String)` regardless of declaration order, and
likewise `True = true` against `Flag(bool)`, which is left with `false`. Tuple variants are then
tested in source order via the same machinery as `JsCast::dyn_into`, with
the first successful conversion taking the value.

Each variant payload type must be convertible from `JsValue`. Place
narrower types before broader ones — for example, a specific exported
struct before `String` — since dispatch is in source order and the first
match wins. Large unions should be avoided in hot paths since each tuple
variant is tested in turn.

### Runtime witnesses

Discrimination only works when the variant's payload type has a meaningful
runtime check. Exported `#[wasm_bindgen]` structs have a real prototype
chain. Imported classes with a JS-side constructor are checked via
`instanceof`. Primitive types like `String`, `bool`, and the numeric types
are checked structurally.

**Interface-only imports do not have a runtime witness.** A type imported
purely for the type system, with no JS-side construct of that name, has an
`instanceof` check that always returns `false`:

```rust
#[wasm_bindgen]
extern "C" {
    // No JS-side `Shape` exists at runtime.
    #[wasm_bindgen(typescript_type = "Shape")]
    pub type Shape;
}
```

A dynamic union variant whose payload is `Shape` will *never* match
through the normal dispatch chain. The next section describes the
supported pattern for this case.

For interface-only types you can also supply your own test via
[`is_type_of`](../attributes/on-js-imports/is_type_of.md) if a runtime test
is genuinely possible, which is then how a variant of the type is told from
the others. It is a Rust predicate, `#[wasm_bindgen(is_type_of = my_check)]`,
or a test of the value's properties that is written as a TypeScript type and
runs as one call into JS:

```rust
#[wasm_bindgen]
extern "C" {
    // An object whose `kind` is `"circle"`.
    #[wasm_bindgen(is_type_of = { kind: "circle" })]
    pub type Circle;

    // An object that has a `sides` property.
    #[wasm_bindgen(is_type_of = { sides })]
    pub type Polygon;
}

#[wasm_bindgen]
pub enum Shape {
    Circle(Circle),
    Polygon(Polygon),
}
```

### A test on a variant

Where two payload types both pass their own tests of a value, a tuple variant
can be given the test it is read by, with
[`is_type_of`](../attributes/on-js-imports/is_type_of.md#on-a-variant-of-a-dynamic-union)
on the variant. It is then that test alone that tells the variant, in place of
the test of its type:

```rust
#[wasm_bindgen]
extern "C" {
    pub type Message;

    #[wasm_bindgen(is_type_of = { role: "user" | "system" })]
    pub type EasyMessage;
}

#[wasm_bindgen]
pub enum SendItem {
    // A message whose `content` is an array.
    #[wasm_bindgen(is_type_of = { role: "user" | "system", content: any[] })]
    Message(Message),
    // Any other message, by the test of `EasyMessage`.
    EasyMessage(EasyMessage),
}
```

A value that passes the test is cast to the payload type unchecked, so the
payload is a type that implements `JsCast`, such as an imported type or
`JsValue`. Variants are still tried in source order, and a variant without
the attribute is tested as described above. A class in the test is the Rust
path of an imported type, as it is in the test of a type, read where the enum
is written: `#[wasm_bindgen(is_type_of = Shape & { sides: 4 })]`.

### Fallback variant

Mark the enum with `#[wasm_bindgen(fallback)]` to make the *last* tuple
variant act as an unconditional catch-all. This is the supported pattern
for unions where the trailing variant has no meaningful runtime check:

```rust
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(typescript_type = "Shape")]
    pub type Shape;
}

#[wasm_bindgen(fallback)]
pub enum ApiResult {
    Loading = "loading",
    Empty = "empty",
    Anything(Shape),
}

#[wasm_bindgen]
pub fn echo(r: ApiResult) -> ApiResult { r }
```

```typescript
export type ApiResult = "loading" | "empty" | Shape;
```

Dispatch still runs the literal match first, so `"loading"` and
`"empty"` route to their named variants. Anything else — any object,
number, or other value — is unconditionally accepted as `Anything(_)`.

The fallback rule applies only to the last tuple variant. Earlier tuple
variants still run their normal runtime check, or their own `is_type_of`, so
you can place narrower typed variants before the catch-all:

```rust
#[wasm_bindgen(fallback)]
pub enum Mixed {
    Loading = "loading",
    Specific(MyExportedStruct),  // tested first via instanceof
    Anything(Shape),             // accepts anything that didn't match above
}
```

### Nesting and `Option`

A variant payload may itself be another dynamic union or a string enum, and
the union may appear inside `Option`:

```rust
#[wasm_bindgen]
pub enum Inner { Foo = "foo", Bar = "bar", Number(u32) }

#[wasm_bindgen]
pub enum Outer { Loading = "loading", Wrapped(Inner), Themed(Theme), Bare(Foo) }

#[wasm_bindgen]
pub fn maybe(o: Option<Outer>) -> Option<Outer> { o }
```

The generated TypeScript flattens the inner alias by name and renders the
optional with the standard wasm-bindgen pattern:

```typescript
export type Inner = "foo" | "bar" | number;
export type Outer = "loading" | Inner | Theme | Foo;

export function maybe(o?: Outer | null): Outer | undefined;
```

### Vectors

`Vec<T>` and `Box<[T]>` of a dynamic union cross in both directions as a JS
array, each element converted exactly as a single value is, so `fallback`
and nested unions behave the same:

```rust
#[wasm_bindgen]
pub fn shapes(list: Vec<Outer>) -> Vec<Outer> { list }
```

```ts
export function shapes(list: Outer[]): Outer[];
```

An array holding an element that matches no variant of a union without a
`fallback` throws, as a single value does, and Rust drops the whole array.

A union is lent to an imported function, as `&Shape` or in a `&[Shape]`,
where each of its payloads can be, which an exported struct can't. JS is
given a fresh value for each, its own to keep:

```rust
#[wasm_bindgen]
pub enum Shape { Circle = "circle", Sides(u32), Named(String) }

#[wasm_bindgen]
extern "C" {
    fn draw(shapes: &[Shape]);
}
```

### Hiding the type alias

By default the generated TypeScript alias is emitted as `export type`. To
keep the alias module-private, mark the enum with `private`:

```rust
#[wasm_bindgen(private)]
pub enum InternalState { /* ... */ }
```

The same flag is honoured by string enums and by C-style enums.
