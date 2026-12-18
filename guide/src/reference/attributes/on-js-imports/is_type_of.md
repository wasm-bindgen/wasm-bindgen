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
    #[wasm_bindgen(extends = Entry, is_type_of = { body, bodyUsed })]
    type EntryBody;

    // An instance of a class whose property is equal to a literal.
    #[wasm_bindgen(is_type_of = web_sys::DomException & { name: "AbortError" })]
    type AbortError;

    // Either alternative, the second with a property that is either literal.
    #[wasm_bindgen(is_type_of = { kind: "fail" } | { kind: "fatal", code: 1 | 2 })]
    type Failure;

    // An object whose properties hold values of these types.
    #[wasm_bindgen(is_type_of = { role: "user", content: string | any[], sent: js_sys::Date })]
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
any of them is of the type. An alternative is a [class](#classes), an
[object type](#object-types), or both joined by `&`. A class is also a
[type of a property](#the-type-of-a-property).

### Classes

A class is the Rust path of an imported type, and the value is an
`instanceof` the JS class of that type:

```rust
#[wasm_bindgen(raw_module = "./shapes.js")]
extern "C" {
    type Shape;

    #[wasm_bindgen(js_namespace = geometry, js_name = Point)]
    type Dot;

    // `value instanceof Shape && value.sides === 4`, of the `Shape` that
    // `./shapes.js` exports.
    #[wasm_bindgen(extends = Shape, is_type_of = Shape & { sides: 4 })]
    type Square;

    // `value instanceof geometry.Point`, or `value instanceof Date` of the
    // global `Date`.
    #[wasm_bindgen(is_type_of = Dot | js_sys::Date)]
    type DotOrDate;
}
```

The path is read where the attribute is written, as the path of any type is:
`Shape`, `self::Shape`, `js_sys::Date`, an alias, a type of another crate.
The class is the one that the declaration of that type imports, by the
`module` of its `extern` block and its `js_namespace`, `js_name` and
`vendor_prefix`. So a test names the same class in whichever block it is
written, with a `module` or without, and no name of JS is written in it.

* Type arguments are allowed and change nothing: `js_sys::Array<JsString>`
  is `instanceof Array`. A type parameter of the type that the test is on
  is not in scope in it, so it can't be one of them.
* The test is `instanceof` and nothing more, whatever the `is_type_of` of
  the type that is named: `js_sys::Array` is `instanceof Array` here, and not
  `Array.isArray`. So a type can name itself, for a class that a property
  narrows: `#[wasm_bindgen(is_type_of = Circle & { kind: "circle" })]` on
  `type Circle`.
* A path that is no imported type is a compile error.
* A word that is a type in TypeScript, such as `string` or `any`, is no
  class: as the type of a property it is that type, and elsewhere an error.
  An imported type of such a name is written as a longer path,
  `self::string`.
* A path alone is a Rust function, so a class alone has an object type with
  no property beside it: `is_type_of = Shape & {}`.
* Two types of one name whose tests name a class and are written the same,
  in two function bodies that one call of a `macro_rules!` macro expands to,
  are a compile error: a symbol is defined twice.

### Object types

An object type is a list of properties in braces, with a `,` or a `;`
between them:

```rust
#[wasm_bindgen]
extern "C" {
    // `"body" in value && value.kind === "ok" && "content-type" in value`
    #[wasm_bindgen(is_type_of = { body, kind: "ok", "content-type" })]
    type Body;
}
```

Without a class, the value is a non-null object, as `JsValue::is_object` has
it. Unlike in TypeScript, a primitive such as a string therefore passes no
object type, and neither does a function. `{}` is any such object, and
`Class & {}` any instance of the class.

A property is a name, or `name: type`. A name alone is `name: any`, as a
property without a type is in TypeScript: it only has to be there. A name is
written as it is in JS, where any word is one, `type` and `true` included, and
a name that is no identifier is a string, `"content-type"`. The properties
are tested in the order they are written, after the class. Each is named
once in an object type and read once, and none is read once one has failed.

### The type of a property

The type of a property is one of the following, or a union of them joined by
`|`, which a property that is of any of its members passes:

| Type | Test |
|---|---|
| `name`, `name: any`, `name: unknown` | `"name" in value`: the property is there, whatever it holds |
| `name: "text"`, `name: 1.5`, `name: true`, `name: null` | `value.name === "text"`, and so on: a string, a number, `true`, `false` or `null` |
| `name: string`, `name: number`, `name: boolean`, `name: bigint` | `typeof value.name === 'string'`, and so on |
| `name: any[]`, `name: unknown[]` | `Array.isArray(value.name)` |
| `name: js_sys::Date`, `name: Shape` | `value.name instanceof Date`, and so on: a [class](#classes) |

`any` and `unknown` are not members of a union, of which they would be the
whole.

A class as the type of a property is what the class of an alternative is: the
Rust path of an imported type, read where the attribute is written, for
`instanceof` the JS class that the declaration of that type imports. All that
is said of [classes](#classes) holds of it, so its type arguments change
nothing, a path that is no imported type is a compile error, and
`js_sys::Array` is `instanceof Array`, where `any[]` is `Array.isArray`:

```rust
#[wasm_bindgen(raw_module = "./shapes.js")]
extern "C" {
    type Shape;

    // `value.outline instanceof Shape`, of the `Shape` that `./shapes.js`
    // exports, and `value.at` a string or an instance of the global `Date`.
    #[wasm_bindgen(is_type_of = { outline: Shape, at: string | js_sys::Date })]
    type Outlined;
}
```

The lower-case words of the table are types only as they are written there,
alone: `string` is what `typeof` calls a string, where `self::string` and
`string<T>` are paths, and so classes, and `String` is the type of that name
in Rust, which is no imported type. `object`, `function`, `symbol`, `never`,
`void` and `undefined` are no type that is tested, and each is an error
rather than a class of that name, which is written as a longer path too.

What TypeScript has beyond this is an error: the type of what an array holds
(`string[]`), an object type or a tuple as the type of a property,
`readonly`, a property that may be absent (`name?: type`), parentheses, and
any intersection but that of a class and an object type. A property that the
value doesn't have is `undefined`, which is of no type here.

An alternative whose class is a global that isn't defined where the code runs
is false, whether the class is its own or in the type of a property, as that
of a type declared for a TypeScript interface is, and so is one where reading
a property throws, as a getter or a proxy may: the others are still tried.
The members of a union are tested in the order they are written, so a class
is only looked for where the property is of no member ahead of it: with
`content: string | Missing | number`, a string passes and a number fails the
alternative, as `Missing` is looked for before it.

### A test or a Rust expression

A value made of paths and object types, joined by `|` and by the `&` of a
class and its object type, is a test in JS if it has an object type or a `|`.
Anything else is a Rust expression, as a path alone and a closure are.

Braces are an object type where they are empty or start with a property: a
name and then a `:`, a `,`, a `;` or the closing brace. So `{ check }` is the
test of a property named `check`, and not a block that evaluates to a
function: that function is written `check`.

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
    #[wasm_bindgen(is_type_of = { role, content })]
    type Message;

    // `{ role, content }`, where `content` is a string or an array.
    #[wasm_bindgen(is_type_of = { role, content })]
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
* A [class](#classes) that the test names, as an alternative or as the type
  of a property, is the Rust path of an imported type as it is on a type,
  read where the enum is written. So it names any imported type that is in
  scope there, whatever the `extern` block that declares it: one of a
  `module`, one in a `js_namespace`, one of another crate.

```rust
#[wasm_bindgen(raw_module = "./shapes.js")]
extern "C" {
    type Shape;
}

#[wasm_bindgen]
pub enum Drawn {
    // `value instanceof Shape && value.sides === 4`, of the `Shape` that
    // `./shapes.js` exports.
    #[wasm_bindgen(is_type_of = Shape & { sides: 4 })]
    Square(Shape),
    // `value instanceof Date`, or an object whose `at` is one.
    #[wasm_bindgen(is_type_of = js_sys::Date | { at: js_sys::Date })]
    Dated(JsValue),
    Other(String),
}
```

The attribute is an error on a variant with no type, and on the last tuple
variant of a `fallback` union, which takes whatever is left and so would
never run it. It is read where it is written on the variant: one inside a
`cfg_attr` would not be, so a `wasm_bindgen` attribute there is an error.
