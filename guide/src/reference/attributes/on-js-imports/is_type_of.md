# `is_type_of`

The `is_type_of` attribute sets the test that tells whether a JS value is of an
imported type, in place of `instanceof` of the type's class. It is what
[`JsCast::is_type_of`] runs, and so what `has_type`, `dyn_into`, `dyn_ref`,
`TryFromJsValue` and the variants of a
[dynamic union](../../types/enums.md#dynamic-unions) go by.
`JsCast::instanceof` and `is_instance_of` stay the `instanceof` of the type's
own class.

The test is either a Rust function or a test of the value in JS. A
[variant of a dynamic union](#on-a-variant-of-a-dynamic-union) takes one as
well, in place of the test of its type.

[`JsCast::is_type_of`]: https://docs.rs/wasm-bindgen/latest/wasm_bindgen/trait.JsCast.html#method.is_type_of

## A Rust function

Any expression of type `fn(&JsValue) -> bool`:

```rust
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(is_type_of = JsValue::is_object)]
    type Options;

    #[wasm_bindgen(is_type_of = |value| value.as_f64().is_some())]
    type Count;
}
```

## A test in JS

A type that JS has no class for, such as a TypeScript interface, is told from
others by its properties. The test is written in the attribute and runs as one
call into JS:

```rust
#[wasm_bindgen]
extern "C" {
    type Entry;

    // Any object that has both properties.
    #[wasm_bindgen(extends = Entry, is_type_of = [body, bodyUsed])]
    type EntryBody;

    // An instance of a class whose property is equal to a literal.
    #[wasm_bindgen(extends = DomException, is_type_of = DOMException[name = "AbortError"])]
    type AbortError;

    // Either alternative.
    #[wasm_bindgen(is_type_of = [kind = "fail"] | [kind = "fatal", code = 1])]
    type Failure;

    // An object whose property holds a kind of value.
    #[wasm_bindgen(is_type_of = [role = "user", content: array, sent: Date])]
    type UserMessage;
}
```

for which the generated JS tests are

```js
typeof value === 'object' && value !== null && "body" in value && "bodyUsed" in value

value instanceof DOMException && value.name === "AbortError"

typeof value === 'object' && value !== null && value.kind === "fail"
// and, if that is false,
typeof value === 'object' && value !== null && value.kind === "fatal" && value.code === 1

typeof value === 'object' && value !== null && value.role === "user" && Array.isArray(value.content) && value.sent instanceof Date
```

The test is one or more alternatives joined by `|`, and a value that passes
any of them is of the type. An alternative is a class, a list of properties in
brackets, or both:

* A **class** is a JS path such as `DOMException` or `Temporal.Duration`, and
  the value is an `instanceof` it. The path is written in full, whatever the
  `js_namespace` and `js_name` of the type, and is found as the type's own
  name is: in the `module` of its `extern` block, and otherwise as a global.
  Without a class, the value is any non-null object, as `JsValue::is_object`
  has it: a function is not one.
* A **property** is one of
  * `name`, which the value has (`"name" in value`),
  * `name = literal`, which the value's property is strictly equal to
    (`value.name === literal`), where a literal is a string, a number, `true`,
    `false` or `null`,
  * `name: kind`, which the value's property holds a kind of value of, as
    listed below.

  A name that is no identifier is a string:
  `["content-type": string, "last-error" = null]`. The properties are tested
  in the order they are written, after the class, and none is read once one
  has failed.

The **kind** of value that a property holds is one of five words, or a class:

| Kind | Test |
|---|---|
| `name: string` | `typeof value.name === 'string'` |
| `name: number` | `typeof value.name === 'number'` |
| `name: boolean` | `typeof value.name === 'boolean'` |
| `name: bigint` | `typeof value.name === 'bigint'` |
| `name: array` | `Array.isArray(value.name)` |
| `name: Date`, `name: Temporal.Instant` | `value.name instanceof Date`, `value.name instanceof Temporal.Instant` |

Any path but those five words is a class, which is written and found as the
class of an alternative is. A class whose whole name is one of the words, such
as a class `string`, is therefore not a kind that can be written, short of a
path to it such as `globalThis.string`. The same holds of `object`,
`function`, `symbol` and `undefined`, the rest of what `typeof` tells: alone,
each is an error and not a class, so that it is free to become a kind. A
property that the value doesn't have is of no kind.

An alternative whose class isn't defined where the code runs is false,
whether the class is its own or the kind of a property, and so is one where
reading a property throws, as a getter or a proxy may: the others are still
tried.

A path alone is a Rust function, so a class alone has empty brackets:
`is_type_of = DOMException[]`. In all, a value that starts with a bracket, and
one made of dotted paths, brackets and `|` that has a bracket or a `|`, is a
test in JS. Anything else is a Rust expression, which parentheses always
make of one that would read as a test.

With a test of its own, a type can be a variant of a dynamic union ahead of
the type it extends:

```rust
#[wasm_bindgen(fallback)]
pub enum GetResult {
    EntryBody(EntryBody),
    Entry(Entry),
}
```

An object with `body` and `bodyUsed` is read as `GetResult::EntryBody`, and
anything else as `GetResult::Entry`.

## On a variant of a dynamic union

Two types of a union may both pass their own tests of one value, where what
tells them apart is only known to the union. A tuple variant of a
[dynamic union](../../types/enums.md#dynamic-unions) takes an `is_type_of` of
its own for this, which is then the test the variant is read by, in place of
the test of its type:

```rust
#[wasm_bindgen]
extern "C" {
    // `{ role, content }`, where `content` is an array.
    #[wasm_bindgen(is_type_of = [role, content])]
    type Message;

    // `{ role, content }`, where `content` is a string or an array.
    #[wasm_bindgen(is_type_of = [role, content])]
    type EasyMessage;
}

#[wasm_bindgen]
pub enum SendItem {
    #[wasm_bindgen(is_type_of = [role = "user", content: array] | [role = "system", content: array])]
    Message(Message),
    EasyMessage(EasyMessage),
}
```

`{ role: "user", content: [] }` is read as `SendItem::Message` and
`{ role: "user", content: "hi" }` as `SendItem::EasyMessage`, where without
the attribute both are a `Message`, the first variant whose type they are.

The attribute takes what it takes on a type, a test in JS or a Rust function,
and a test in JS runs as one call into JS. A value that passes the test is
the variant, and one that doesn't is not:

* The test is all that is run. The value is cast to the type of the variant
  unchecked, by `JsCast::unchecked_into`, so that type is one that implements
  `JsCast`, as an imported type and `JsValue` do, and a value that passes need
  not pass the test of the type.
* The variants are tried in the order they are written as before, the
  literals first, and a variant without the attribute is read by the test of
  its type.
* A class that the test names is a global, since an enum is not declared in
  the `extern` block of a module.

The attribute is an error on a variant with no type, and on the last tuple
variant of a `fallback` union, which takes whatever is left and so would
never run it.
