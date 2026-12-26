# Debug Information

Currently, debug information in the form of DWARF, is stripped away from the output module.
To keep it, use [`--keep-debug`](cli.html#--keep-debug) with the CLI.

Most environments don't support DWARF information natively but you can use a JavaScript library
such as [wasm-stack-trace](https://github.com/membrane-io/wasm-stack-trace) to get file,
line/column, and demangled symbols in your stack traces.

You can also follow the [Debug C/C++ WebAssembly](https://developer.chrome.com/docs/devtools/wasm) 
guide to get DWARF support in Chrome. This doesn't just demangle symbols in your stacktraces, but 
also allows for live debugging in the dev-tools or in external editors have a debugger bridge to
Chrome.

The `wasm-bindgen-test-runner` currently generates DWARF debug information for tests by default.

Use [`--split-debug-info`](cli.html#--split-debug-info) to write the DWARF to a
separate `<name>_bg.debug.wasm` file. For debuggers like the VS Code DWARF
extension, provide `--debug-info-url` with the absolute URL where the debug
Wasm module will be served in order to satisfy the debugger's absolute URL
requirement.

Use [`--source-map`](cli.html#--source-map) to turn the DWARF into a source
map, `<name>_bg.wasm.map`, so tools that read source maps, such as Chrome's
developer tools, can show source files and lines in stack traces, with a frame
for each inlined call. By default the map has no variables. The main file no
longer carries the DWARF, unless `--keep-debug` or `--split-debug-info` is
given. Build with `debug = "limited"` in the Cargo profile for full function
names; `"line-tables-only"` gives locations and short names. The map names its
sources by the paths in the DWARF, which `--remap-path-prefix` in `RUSTFLAGS`
can shorten. If the input has no DWARF line tables, for example a release
build without `debug`, the map is empty and `wasm-bindgen` prints a warning.
If you optimize the module afterwards, pass the map through `wasm-opt` with
`--input-source-map` and `--output-source-map` so that it still matches.
Binaryen 133 and older keep the mappings but drop the scopes.

With [`--source-map-variables`](cli.html#--source-map-variables), the map also
lists each function's parameters and variables, with how to read their values
in a paused frame, so Chrome's developer tools show them in the Scope pane.
Only full DWARF (`debug = 2`, the default of Cargo's dev profile) describes
variables, and a variable whose location or type isn't translated exactly
shows as unavailable. Variables make the map larger, and `wasm-opt` drops
them, Binaryen 134 included, so the Scope pane shows none after it runs.
