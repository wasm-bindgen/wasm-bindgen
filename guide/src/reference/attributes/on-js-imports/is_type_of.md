# `is_type_of`

The `is_type_of` attribute sets the test that tells whether a JS value is of an
imported type, in place of `instanceof` of the type's class. It is what
[`JsCast::is_type_of`] runs, and so what `has_type`, `dyn_into`, `dyn_ref`,
`TryFromJsValue` and the variants of a
[dynamic union](../../types/enums.md#dynamic-unions) go by.
`JsCast::instanceof` and `is_instance_of` stay the `instanceof` of the type's
own class.

The test is either a Rust function or a test of the value in JS, which is
written as a TypeScript type. A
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
others by its properties. The test is written in the attribute as a TypeScript
type, and runs as one call into JS:

```rust
#[wasm_bindgen]
extern "C" {
    type Entry;

    // Any object that has both properties.
    #[wasm_bindgen(extends = Entry, is_type_of = { body: any, bodyUsed: any })]
    type EntryBody;

    // An instance of a class whose property is equal to a literal.
    #[wasm_bindgen(extends = DomException, is_type_of = DOMException & { name: "AbortError" })]
    type AbortError;

    // Either alternative, the second with a property that is either literal.
    #[wasm_bindgen(is_type_of = { kind: "fail" } | { kind: "fatal", code: 1 | 2 })]
    type Failure;

    // An object whose properties hold values of these types.
    #[wasm_bindgen(is_type_of = { role: "user", content: string | any[], sent: Date })]
    type UserMessage;
}
```

for which the generated JS tests are

```js
typeof value === 'object' && value !== null && "body" in value && "bodyUsed" in value

value instanceof DOMException && value.name === "AbortError"

typeof value === 'object' && value !== null && value.kind === "fail"
// and, if that is false,
typeof value === 'object' && value !== null && value.kind === "fatal" && (property = value.code, property === 1 || property === 2)

typeof value === 'object' && value !== null && value.role === "user" && (property = value.content, typeof property === 'string' || Array.isArray(property)) && value.sent instanceof Date
```

Every test is a valid TypeScript type, of the few forms listed here, and it
is checked one level deep: of the value and of each property it names, not of
what a property holds in turn.

The test is one or more alternatives joined by `|`, and a value that passes
any of them is of the type. An alternative is a class, an object type, or
both joined by `&`:

* A **class** is a JS path such as `DOMException` or `Temporal.Duration`, and
  the value is an `instanceof` it. The path is written in full, whatever the
  `js_namespace` and `js_name` of the type, and is found as the type's own
  name is: in the `module` of its `extern` block, and otherwise as a global.
* An **object type** is a list of properties in braces, each `name: type`,
  with a `,` or a `;` between them. Without a class, the value is a non-null
  object, as `JsValue::is_object` has it. Unlike in TypeScript, a primitive
  such as a string therefore passes no object type, and neither does a
  function. `{}` is any such object, and `Class & {}` any instance of the
  class.

  A name is written as it is in JS, where any word is one, `type` and `true`
  included, and a name that is no identifier is a string,
  `{ "content-type": any }`. The properties are tested in the order they are
  written, after the class. Each is read once, and none is read once one has
  failed.

The **type** of a property is one of the following, or a union of them joined
by `|`, which a property that is of any of its members passes:

| Type | Test |
|---|---|
| `name: any`, `name: unknown` | `"name" in value`: the property is there, whatever it holds |
| `name: "text"`, `name: 1.5`, `name: true`, `name: null` | `value.name === "text"`, and so on: a string, a number, `true`, `false` or `null` |
| `name: string`, `name: number`, `name: boolean`, `name: bigint` | `typeof value.name === 'string'`, and so on |
| `name: any[]`, `name: unknown[]` | `Array.isArray(value.name)` |
| `name: Date`, `name: Temporal.Instant` | `value.name instanceof Date`, and so on: a class |

`any` and `unknown` are not members of a union, of which they would be the
whole. The lower-case words are types only as they are written here: any other
path is a class, which is written and found as the class of an alternative is,
so `String` and `globalThis.string` are classes, and `Array` is too, where
`any[]` is the type of an array. `object`, `function`, `symbol`, `never`,
`void` and `undefined` are no type that is tested, and each is an error
rather than a class of that name.

What TypeScript has beyond this is an error: the type of what an array holds
(`string[]`), an object type or a tuple as the type of a property, type
arguments, `readonly`, a property that may be absent (`name?: type`),
parentheses, and any intersection but that of a class and an object type. A
property that the value doesn't have is `undefined`, which is of no type
here.

An alternative whose class isn't defined where the code runs is false,
whether the class is its own or in the type of a property, and so is one
where reading a property throws, as a getter or a proxy may: the others are
still tried. The members of a union are tested in the order they are written,
so a class is only looked for where the property is of no member ahead of it.

A path alone is a Rust function, so a class alone has an object type with no
property beside it: `is_type_of = DOMException & {}`. In all, a value made of
dotted paths and object types, joined by `|` and by the `&` of a class and its
object type, is a test in JS if it has an object type or a `|`. Braces are an
object type where they are empty or start with a property and its `:`.
Anything else is a Rust expression, as a block `{ check }` and a closure are.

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
    #[wasm_bindgen(is_type_of = { role: any, content: any })]
    type Message;

    // `{ role, content }`, where `content` is a string or an array.
    #[wasm_bindgen(is_type_of = { role: any, content: any })]
    type EasyMessage;
}

#[wasm_bindgen]
pub enum SendItem {
    #[wasm_bindgen(is_type_of = { role: "user" | "system", content: any[] })]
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
