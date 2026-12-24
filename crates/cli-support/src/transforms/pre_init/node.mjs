// Runs a module's pre-init function in V8 and writes the state it leaves to
// stdout. It's run as `node --input-type=module -e <this> -- <config>`, with
// the module on stdin, so nothing touches the file system:
//
//   <config>  JSON: the run, memory and global-prefix export names, and the
//             type of each exported mutable global
//   stdout    one line of JSON (`{"globals": [...], "memory": <bytes>}`),
//             then the memory's bytes
//
// Every import goes through `host`, which fails the build: there's no JS to
// answer an import before the snapshot.
import fs from "node:fs";

const config = JSON.parse(process.argv[1]);
const RUN = config.run;
const MEMORY = config.memory;
const GLOBAL_PREFIX = config.globalPrefix;
const types = config.globals;
const module = new WebAssembly.Module(fs.readFileSync(0));

const called = [];
function host(imp) {
  return () => {
    called.push(`${imp.module}.${imp.name}`);
    throw new Error(`pre-init called the import ${imp.module}.${imp.name}`);
  };
}

const imports = {};
for (const imp of WebAssembly.Module.imports(module)) {
  const ns = (imports[imp.module] ??= {});
  if (imp.kind === "function") {
    ns[imp.name] = host(imp);
  } else if (imp.kind === "tag") {
    // wasm-bindgen's only tag import is the JS tag.
    ns[imp.name] = WebAssembly.JSTag ?? new WebAssembly.Tag({ parameters: ["externref"] });
  } else {
    fail(`the module imports a ${imp.kind} (${imp.module}.${imp.name}), which pre-init doesn't support`);
  }
}

function fail(message) {
  console.error(message);
  process.exit(1);
}

const { exports } = new WebAssembly.Instance(module, imports);
const tables = Object.values(exports).filter((v) => v instanceof WebAssembly.Table);
const contents = (t) => Array.from({ length: t.length }, (_, i) => t.get(i));
const before = tables.map(contents);

let error;
try {
  exports[RUN]();
} catch (e) {
  error = e;
}
// The first import called is the one the function made; the module's own
// error handling may call more after it.
if (called.length) {
  fail(`pre-init called JavaScript (${called[0]}). It may only run Wasm code: no console, Date, randomness or bindings.`);
}
if (error) {
  fail(error instanceof WebAssembly.RuntimeError ? `pre-init trapped: ${error.message} (a panic aborts)` : String(error?.stack ?? error));
}
for (const [i, t] of tables.entries()) {
  const after = contents(t);
  if (after.length !== before[i].length || after.some((v, j) => v !== before[i][j])) {
    fail("pre-init changed a table, which a snapshot can't keep");
  }
}

const view = new DataView(new ArrayBuffer(8));
const globals = types.map((ty, i) => {
  const value = exports[`${GLOBAL_PREFIX}${i}`].value;
  switch (ty) {
    case "i32":
      return { i32: value };
    case "i64":
      return { i64: String(value) };
    case "f32":
      view.setFloat32(0, value, true);
      return { f32: view.getUint32(0, true) };
    case "f64":
      view.setFloat64(0, value, true);
      return { f64: String(view.getBigUint64(0, true)) };
    default:
      fail(`unexpected global type ${ty}`);
  }
});
// Node flushes stdout before it exits, as long as nothing calls
// `process.exit` after this.
const memory = new Uint8Array(exports[MEMORY].buffer);
process.stdout.write(`${JSON.stringify({ globals, memory: memory.length })}\n`);
process.stdout.write(memory);
