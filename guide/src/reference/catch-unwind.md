# Catching Panics

By default, when a Rust function exported to JavaScript panics, Rust will abort
and any allocated resources will be leaked. If you build with with
`-Cpanic=unwind` and the `std` feature, Rust panics will be caught at the
JavaScript boundary and converted into JavaScript exceptions, allowing proper
cleanup and error handling.

When enabled, panics in exported Rust functions are caught and thrown as
`PanicError` exceptions in JavaScript. For async functions, the returned promise
is rejected with the `PanicError`.

## Requirements

- **`panic=unwind`** - The panic strategy must be set to `unwind` (not `abort`)
- **`-Zbuild-std`** - Required to rebuild the standard library with the `unwind`
  panic strategy
- **Rust nightly compiler** - `-Zbuild-std` is only available on nightly
- **`std` feature** - `std` support is required to use
  `std::panic::catch_unwind`. to catch panics.
- **Runtime with Wasm exception handling** - `-Cpanic=unwind` emits modern
  (exnref) EH by default and requires Node.js 22.22.3+ / 24.15.0+ or a
  recent browser. For Node.js 20+ support, select legacy EH by adding
  `-Cllvm-args=-wasm-use-legacy-eh` to `RUSTFLAGS`. Legacy EH is still
  supported in modern Node.js, and on this path wasm-bindgen polyfills
  `WebAssembly.JSTag` on the JS side so the legacy `try`/`catch`
  instructions are sufficient — no host `WebAssembly.JSTag` required.
  Node.js 18 is not supported on this path because its V8 10.2 has
  unrelated funcref interop bugs that affect the wasm-bindgen runtime.

> On `wasm32-unknown-emscripten`, `panic=unwind` is the default and `std` is
> prebuilt for it, so no nightly toolchain or `-Zbuild-std` is required there.
> Emscripten emits the legacy EH dialect by default; exnref is available with
> `-sWASM_LEGACY_EXCEPTIONS=0` plus a `-Zbuild-std` rebuild. See
> [Emscripten](emscripten.md#panics).

## Building

Build your project with the required flags:

```bash
RUSTFLAGS="-Cpanic=unwind" cargo +nightly build --target wasm32-unknown-unknown -Zbuild-std=std,panic_unwind
```

Or set these in `.cargo/config.toml`:

```toml
[unstable]
build-std = ["std", "panic_unwind"]

[build]
target = "wasm32-unknown-unknown"
rustflags = ["-C", "panic=unwind"]

[profile.release]
panic = "unwind"
```

Then build with:

```bash
cargo +nightly build
```

## How It Works

### Synchronous Functions

When a synchronous exported function panics, the panic is caught and a
`PanicError` is thrown to JavaScript:

```rust
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("division by zero");
    }
    a / b
}
```

```javascript
import { divide } from './my_wasm_module.js';

try {
    divide(10, 0);
} catch (e) {
    console.log(e.name);    // "PanicError"
    console.log(e.message); // "division by zero"
}
```

### Async Functions

For async functions, panics cause the returned promise to be rejected with a
`PanicError`:

```rust
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub async fn fetch_data(url: String) -> Result<JsValue, JsValue> {
    if url.is_empty() {
        panic!("URL cannot be empty");
    }
    // ... fetch implementation
    Ok(JsValue::NULL)
}
```

```javascript
import { fetch_data } from './my_wasm_module.js';

try {
    await fetch_data("");
} catch (e) {
    console.log(e.name);    // "PanicError"
    console.log(e.message); // "URL cannot be empty"
}
```

## Closures

When built with `panic=unwind`, all closure types catch panics by default and
convert them to JavaScript `PanicError` exceptions.

### Direct closures (`&dyn Fn` / `&mut dyn FnMut`)

Direct closure arguments (`&dyn Fn` and `&mut dyn FnMut`) are unwind safe by
default. The `#[wasm_bindgen]` macro auto-injects a `MaybeUnwindSafe` bound,
so the compiler will require callers to wrap non-unwind-safe captured values
(e.g. `Cell<T>`, `&mut T`) in `std::panic::AssertUnwindSafe`. See
[Passing Rust Closures to JavaScript](./passing-rust-closures-to-js.md#unwind-safety)
for details and examples.

```rust
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    fn forEach(cb: &mut dyn FnMut(u32));
}

forEach(&mut |x| {
    if x == 0 {
        panic!("zero not allowed!");
    }
});
```

### `ScopedClosure` constructors

All default `ScopedClosure` constructors (`new`/`own`, `wrap`, `once`,
`once_into_js`, `borrow`, `borrow_mut`) catch panics and require `UnwindSafe`.
Each has two alternative suffixed variants:

- `*_assert_unwind_safe` — catches panics but skips the `UnwindSafe` check
- `*_aborting` — does not catch panics (aborts instead) and does not require `UnwindSafe`

```rust
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    fn setCallback(f: &Closure<dyn FnMut()>);
}

let closure = Closure::new(|| {
    panic!("closure panicked!");
});
setCallback(&closure);
```

```javascript
try {
    triggerCallback();
} catch (e) {
    console.log(e.name);    // "PanicError"
    console.log(e.message); // "closure panicked!"
}
```

See [Passing Rust Closures to JavaScript](./passing-rust-closures-to-js.md) for
more details on closure APIs and the `UnwindSafe` requirement.

## The PanicError Class

When a panic occurs, a `PanicError` JavaScript exception is created with:

- `name` property set to `"PanicError"`
- `message` property containing the panic message (if the panic was created with
  a string message)

If the panic payload is not a `String` or `&str` (e.g., `panic_any(42)`), the message will
be `"No panic message available"`.

### The stack of the panic

A JavaScript error takes its stack where it is made, and the `PanicError` is
made once the panic is caught, after unwinding, so its `stack` starts at the
export or closure that caught the panic rather than at the code that panicked.

Only the panic hook runs while the panic's frames are still there. Call
`wasm_bindgen::handler::capture_panic` from it to make the `PanicError` at the
panic instead:

```rust
use std::panic;

let default_hook = panic::take_hook();
panic::set_hook(Box::new(move |info| {
    default_hook(info);
    wasm_bindgen::handler::capture_panic(info);
}));
```

The panic is then thrown to JavaScript as that `PanicError`. It does nothing
unless built with `panic=unwind`.

V8 keeps 10 frames of a stack by default, and a panic hook is called through
about as many, so raise `Error.stackTraceLimit` for the stack to reach the
code that panicked.

## Limitations

### Nightly Only

This feature requires a nightly Rust compiler and will not work on stable Rust.

### UnwindSafe Requirement

Exported function arguments and closure captures must satisfy Rust's `UnwindSafe`
trait. For `&dyn Fn` and `&mut dyn FnMut` import arguments the macro enforces
this via an auto-injected `MaybeUnwindSafe` bound. For captured values that are
not `UnwindSafe` (such as `&mut T`, `Cell<T>`, or `RefCell<T>`), wrap them in
`std::panic::AssertUnwindSafe` before the closure captures them:

```rust
let cell = std::cell::Cell::new(0u32);
let cell_ref = std::panic::AssertUnwindSafe(&cell);
takes_mut_closure(&mut move || { cell_ref.set(cell_ref.get() + 1); });
```

## Hard Aborts

Some errors — `unreachable` instructions, stack overflow, or out-of-memory — are
non-recoverable and cannot be caught by `catch_unwind`. When a hard abort occurs
the Wasm instance is permanently poisoned and subsequent export calls will throw
`"Module terminated"`.

wasm-bindgen provides abort handlers and a reinit mechanism for responding to
these events and optionally recovering. See
[Handling Aborts](./handling-aborts.md) for details on `set_on_abort`,
`schedule_reinit()`, `set_on_reinit`, and host-initiated termination.

## See Also

- [`catch` attribute](./attributes/on-js-imports/catch.md) - For catching
  JavaScript exceptions in Rust
- [`Result<T, E>` type](./types/result.md) - For explicit error handling between
  Rust and JavaScript
