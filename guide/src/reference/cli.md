# The `wasm-bindgen` Command Line Interface

The `wasm-bindgen` command line tool has a number of options available to it to
tweak the JavaScript that is generated. The most up-to-date set of flags can
always be listed via `wasm-bindgen --help`.

## Installation

```
cargo install -f wasm-bindgen-cli
```

## Usage

```
wasm-bindgen --out-dir pkg ./target/wasm32-unknown-unknown/release/crate.wasm
```

## Options

### `--out-dir DIR`

This required option specifies where to write the generated files. For example,
the command above writes the JavaScript bindings, TypeScript declarations, and
processed WebAssembly binary to the `pkg` directory.

### `--target`

This flag indicates what flavor of output what `wasm-bindgen` should generate.
For example it could generate code to be loaded in a bundler like Webpack, a
native web page, or Node.js. For a full list of options to pass this flag, see
the section on [deployment]

[deployment]: deployment.html

### `--no-modules-global VAR`

When `--target no-modules` is used this flag can indicate what the name of the
global to assign generated bindings to.

For more information about this see the section on [deployment]

### `--typescript`

Output a TypeScript declaration file for the generated JavaScript bindings. This
is on by default.

### `--no-typescript`

By default, a `*.d.ts` TypeScript declaration file is generated for the
generated JavaScript bindings, but this flag will disable that.

### `--omit-imports`

When the `module` attribute is used with the `wasm-bindgen` macro, the code
generator will emit corresponding `import` or `require` statements in the header
section of the generated javascript. This flag causes those import statements to
be omitted. This is necessary for some use cases, such as generating javascript
which is intended to be used with Electron (with node integration disabled),
where the imports are instead handled through a separate preload script.

### `--debug`

Generates a bit more JS and Wasm in "debug mode" to help catch programmer
errors, but this output isn't intended to be shipped to production.

### `--no-demangle`

When post-processing the `.wasm` binary, do not demangle Rust symbols in the
"names" custom section.

### `--keep-lld-exports`

When post-processing the `.wasm` binary, do not remove exports that are
synthesized by Rust's linker, LLD.

### `--keep-debug`

When post-processing the `.wasm` binary, do not strip DWARF debug info custom
sections. See [debug information] for more.

[debug information]: debug-info.html

### `--split-debug-info`

Write the DWARF debug info to a separate `<name>_bg.debug.wasm` file next to
the main `<name>_bg.wasm` file. The main file gets an `external_debug_info`
custom section that holds the URL of the debug info file. This flag
implies `--keep-debug`. See [debug information] for more.

### `--debug-info-url <URL>`

Set the URL that `--split-debug-info` records in the main file. The default
is the file name of the debug info file, which resolves relative to the URL
of the main file. Give an absolute URL if you debug with VS Code: its
debugger cannot resolve a relative URL. This option requires
`--split-debug-info`.

### `--source-map`

Write a source map of the main file to `<name>_bg.wasm.map`, built from its
DWARF, and record the map's URL in a `sourceMappingURL` custom section of the
main file. Besides source locations, the map describes the functions inlined
into each other with source map scopes, so a stack trace can show a frame for
each inlined call. The main file keeps its DWARF only with `--keep-debug` or
`--split-debug-info`. See [debug information] for more.

### `--source-map-url <URL>`

Set the URL that `--source-map` records in the main file. The default is the
file name of the source map, which resolves relative to the URL of the main
file. This option requires `--source-map`.

### `--source-map-variables`

Also list each function's parameters and variables in the scopes of the
source map, with how to read their values in a paused frame, so Chrome's
developer tools can show them in the Scope pane. Only full DWARF (`debug = 2`,
the default of Cargo's dev profile) describes variables, and they make the map
larger. This option requires `--source-map`.

### `--browser`

When generating bundler-compatible code (see the section on [deployment]) this
indicates that the bundled code is always intended to go into a browser so a few
checks for Node.js can be elided.

### `--omit-default-module-path`

Don't add WebAssembly fallback imports in generated JavaScript.

### `--split-linked-modules`

Controls whether wasm-bindgen will split linked modules out into their own
files. Enabling this is recommended, because it allows lazy-loading the linked
modules and setting a stricter Content Security Policy.

wasm-bindgen uses the `new URL('…', import.meta.url)` syntax to resolve the
links to such split out files. This breaks with most bundlers, since the bundler
doesn't know to include the linked module in its output. That's why this option
is disabled by default. Webpack 5 is an exception, which has special treatment
for that syntax.

For other bundlers, you'll need to take extra steps to get it to work, likely by
using a plugin. Alternatively, you can leave the syntax as is and instead
manually configure the bundler to copy all files in `snippets/` to the output
directory, preserving their paths relative to whichever bundled file ends up
containing the JS shim.

On the no-modules target, `link_to!` won't work if used outside of a document,
e.g. inside a worker. This is because it's impossible to figure out what the
URL of the linked module is without a reference point like `import.meta.url`.

### `--js-string-builtins`

Imports `static_string` constants as [JS String Builtins] string constants from
the `wasm:js/string-constants` module, named by the string itself, instead of
defining them in the JS glue. The engine then creates the strings as it
compiles the module.

The generated JS passes the `importedStringConstants` compile option wherever
it compiles the module itself, and provides a fallback import object for
engines that don't support the builtins yet. Targets that leave compiling the
module to the host, such as `bundler`, need the host to resolve the
`wasm:js/string-constants` import as the WebAssembly ESM integration does;
bundlers such as webpack currently fail on it. This option is disabled by
default for that reason. It has no effect without reference types, where
strings are defined in the JS glue as before, and isn't supported for the
Emscripten target, which compiles the module itself.

[JS String Builtins]: https://github.com/WebAssembly/js-string-builtins

### `--ts-typed-array-buffers`

Since TypeScript 5.7, typed arrays are generic over their backing buffer, and a
bare `Uint8Array` means `Uint8Array<ArrayBufferLike>`. Several web APIs (e.g.
`new Blob([...])`, `BlobPart`) only accept views over a non-shared
`ArrayBuffer`.

Owned typed-array return values (Rust `Vec<u8>`, `Box<[u8]>`, and friends) are
always copied out of the Wasm memory into a fresh, non-shared `ArrayBuffer`, so
with this flag enabled the generated TypeScript declares them as
`Uint8Array<ArrayBuffer>` (and similar for the other typed arrays), allowing
them to flow into such APIs without a cast.

Argument types keep the bare `Uint8Array` form, since callers may legitimately
pass views into shared memory.

This flag is off by default because the generic syntax is a type error for
consumers on TypeScript 5.6 and earlier.

### `--force-enable-abort-handler`

Emits the hard-abort detection and abort-handler machinery even when building
with `panic=abort`.

With `panic=unwind` this machinery is generated automatically, since the module
already contains the exception-handling instructions it relies on. A
`panic=abort` build has no such instructions, so the abort hook registered via
`set_on_abort` is never invoked unless this flag is passed. The flag does
nothing for `panic=unwind` builds.

See [Handling Aborts](./handling-aborts.md) for the `set_on_abort` API.

### `--experimental-pre-init <EXPORT>`

Runs the function the module exports as `EXPORT` once, before anything else in
the module's start sequence: before the externref table is set up and before
`#[wasm_bindgen(start)]` functions. Pass it more than once to run several
functions, in the order given. A module without the export is unchanged.

A crate can also list its pre-init exports in a `__wasm_bindgen_pre_init`
custom section, each name followed by a NUL byte; the linker joins the entries
of every crate. They run after the ones given with `--experimental-pre-init`,
in byte order of their names.

The functions must be plain exports that take no arguments and return
nothing, such as `#[no_mangle] pub extern "C" fn init()`, not `#[wasm_bindgen]`
functions. They may only run Wasm code: a call to any import (`console.log`,
`Date`, randomness, `js_sys`/`web_sys`, other bindings) throws, naming the
function. They may only change memory: every mutable global, and the size of
every table, must be as it was when one returns, which the module checks. The
module must have a single memory that isn't imported, shared or 64-bit.

### `--experimental-pre-init-snapshot`

Runs the pre-init functions once at build time instead, and writes the memory
they leave back into the module, so an instance starts with that work already
done: tables built, configuration parsed, regexes compiled. A call to an
import fails the build. The start sequence no longer calls the functions, so
they, and any code and imports only they reach, are removed from the module
and its JS. `WASM_BINDGEN_PRE_INIT_SNAPSHOT` in the environment has the same
effect.

The snapshot is taken by running the module in Node, which needs Node 22 or
later on the build machine (`NODE_BIN` selects one other than the `node` on
`PATH`).

#### Emscripten

Emscripten runs wasm-bindgen with its own arguments, so an Emscripten build
gets its pre-init exports from the `__wasm_bindgen_pre_init` section and asks
for the snapshot with `WASM_BINDGEN_PRE_INIT_SNAPSHOT`. The functions run from
a `__wbindgen_pre_init` export that the glue calls before the start function;
a call to one of wasm-bindgen's imports aborts naming the function, while
Emscripten's C runtime (heap growth, clocks) is answered by the glue.

The snapshot is taken from Emscripten's final output, by running its glue: with
the snapshot asked for, the glue checks for a function at
`globalThis[Symbol.for("wasm-bindgen.pre-init-snapshot")]` right after the
pre-init functions ran. If there is one, it's called with the snapshot, a
`Uint8Array`, and the glue starts nothing else; a host usually stops there,
for example by throwing from it. At run time there's no such function and the
glue goes on as usual. Then

```sh
wasm-bindgen --experimental-pre-init-write-snapshot snapshot.bin app.wasm \
    [--experimental-pre-init-source-map app.wasm.map]
```

writes the snapshot into the module emcc built, in place: instances start from
its memory, and the pre-init functions don't run again. The module's code
keeps its bytes but can move, so a source map given with
`--experimental-pre-init-source-map` is updated with it. Running the glue, and
deciding whether what the functions did is reproducible (for example by
taking the snapshot twice in different environments and comparing), is left
to the build tool.
