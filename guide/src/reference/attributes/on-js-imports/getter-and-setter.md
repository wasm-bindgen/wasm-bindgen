# `getter` and `setter`

These two attributes can be combined with `method` to indicate that this is a
getter or setter method. A `getter`-tagged function by default accesses the
JavaScript property with the same name as the getter function. A `setter`'s
function name is currently required to start with `set_` and the property it
accesses is the suffix after `set\_`.

Consider the following JavaScript class that has a getter and setter for the
`white_russians` property:

```js
class TheDude {
  get white_russians() {
    ...
  }
  set white_russians(val) {
    ...
  }
}
```

We would import this with the following `#[wasm_bindgen]` attributes:

```rust
#[wasm_bindgen]
extern "C" {
    type TheDude;

    #[wasm_bindgen(method, getter)]
    fn white_russians(this: &TheDude) -> u32;

    #[wasm_bindgen(method, setter)]
    fn set_white_russians(this: &TheDude, val: u32);
}
```

Here we're importing the `TheDude` type and defining the ability to access each
object's `white_russians` property. The first function here is a getter and will
be available in Rust as `the_dude.white_russians()`, and the latter is the
setter which is accessible as `the_dude.set_white_russians(2)`. Note that both
functions have a `this` argument as they're tagged with `method`.

Finally, you can also pass an argument to the `getter` and `setter`
properties to configure what property is accessed. When the property is
explicitly specified then there is no restriction on the method name. For
example the below is equivalent to the above:

```rust
#[wasm_bindgen]
extern "C" {
    type TheDude;

    #[wasm_bindgen(method, getter = white_russians)]
    fn my_custom_getter_name(this: &TheDude) -> u32;

    #[wasm_bindgen(method, setter = white_russians)]
    fn my_custom_setter_name(this: &TheDude, val: u32);
}
```

Heads up! `getter` and `setter` functions are found on the constructor's
prototype chain once at load time, cached, and then the cached accessor is
invoked on each access. If you need to dynamically walk the prototype chain on
every access, add the `structural` attribute!

```js
// This is the default function Rust will invoke on `the_dude.white_russians()`:
const white_russians = Object.getOwnPropertyDescriptor(
  TheDude.prototype,
  "white_russians"
).get;

// This is what you get by adding `structural`:
const white_russians = function(the_dude) {
  return the_dude.white_russians;
};
```

## Variables

Without `method` or `static_method_of`, a `getter` reads a JavaScript variable
and a `setter` assigns one, every time the function is called. The variable is
found the way an imported function of that name is: it is a global, a member
of a [`js_namespace`](js_namespace.md), or an export of a
[`module`](module.md).

```js
// counter.js
export let count = 0;
export function increment() {
  count += 1;
}
export const config = { verbose: false };
```

```rust
#[wasm_bindgen(module = "/counter.js")]
extern "C" {
    // The export `count` as the module has it now.
    #[wasm_bindgen(getter)]
    fn count() -> u32;
    fn increment();

    // `config.verbose` and `config.verbose = value`
    #[wasm_bindgen(getter, js_namespace = config)]
    fn verbose() -> bool;
    #[wasm_bindgen(setter, js_namespace = config)]
    fn set_verbose(value: bool);
}

#[wasm_bindgen]
extern "C" {
    // The global `name` and `name = value`
    #[wasm_bindgen(getter)]
    fn name() -> String;
    #[wasm_bindgen(setter)]
    fn set_name(value: &str);

    // `document.title`, where reading it might throw
    #[wasm_bindgen(getter, catch, js_namespace = document)]
    fn title() -> Result<String, JsValue>;
}
```

Each call reads the variable again:

```rust
assert_eq!(count(), 0);
increment();
assert_eq!(count(), 1);
```

The variable is named as the property of a method is: by the function, with
the `set_` of a setter removed, by `getter = name` and `setter = name`, or by
[`js_name`](js_name.md). A symbol needs a `js_namespace` to be read from.

The name of a global is the identifier that JavaScript reads and assigns, so
it has to be one that can name a variable. A reserved word such as `new`,
`this` or `null`, `arguments`, and a name that is no identifier, like `a-b`,
are compile errors, and so is a `setter` of `eval`. With a `js_namespace` the
name is that of a property and can be any of these, as in `ns.new` and
`ns["a-b"]`, and in a `module` it is that of an export, such as `default`.

Unlike a [`static`](../../static-js-objects.md), which is read once and then
cached, the variable is read on every call and can be assigned, and with
[`catch`](catch.md) what its read or its assignment throws is returned as an
`Err`: the exception of a JavaScript accessor, the `ReferenceError` of a global
that isn't declared, or the `TypeError` of a `const`. A getter that returns an
`Option<T>` reads a global that isn't declared, and a namespace that is
missing, as `None`, like an optional `static`.

A getter takes no arguments. A setter takes one and returns nothing, or a
`Result<(), JsValue>` with `catch`. Neither can be `variadic` or `async`, and
on a `constructor` both are ignored with a warning.

A global is assigned by its name, as it is read, so a `let` of a classic
script is assigned too, which is no property of `globalThis`. The assignment
of a global or of a member of a namespace is strict mode code in every output
target, the `nodejs` and `no-modules` ones included: assigning a global that
isn't declared throws a `ReferenceError` and declares nothing, and an
assignment that can have no effect throws a `TypeError`, as of a global that
isn't writable, of a property that has a getter and no setter, or of a
property of a frozen object.

An export of a module can be read, but JavaScript only lets the module that
declares it assign it, so a `setter` in a `module` needs a `js_namespace`: it
assigns a property of an object that the module exports. A CommonJS module
shows a change to an export if it makes the change on its `exports`.

## Well-known symbols

Both `getter` and `setter` accept the explicit bracket-string form
`"[Symbol.<name>]"` to bind to an accessor keyed by a
[well-known symbol][well-known-symbols]:

```rust
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = String)]
    type JsString;

    #[wasm_bindgen(method, js_class = "String", getter = "[Symbol.toPrimitive]")]
    fn to_primitive(this: &JsString) -> String;
}
```

This binds to the `[Symbol.toPrimitive]` getter on `String.prototype`.
Only the exact form `"[Symbol.<ident>]"` is accepted. The same syntax is
also supported by [`js_name`](js_name.html) for non-getter/setter
imports.

[well-known-symbols]: https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Symbol#well-known_symbols
