// Runs a module's pre-init function in V8 and writes the state it leaves to
// stdout. It's run as `node --input-type=module -e <this> -- <config>`, with
// the module on stdin, so nothing touches the file system:
//
//   <config>  JSON: the run and memory export names, the import the module
//             calls when a pre-init function breaks a rule, and the JS
//             expression for its message, of its arguments `f` and `g`
//   stdout    one line of JSON (`{"memory": <bytes>}`), then the memory's
//             bytes
//
// Every other import goes through `host`, which fails the build: there's no
// JS to answer an import before the snapshot.
import fs from "node:fs";

const config = JSON.parse(process.argv[1]);
const RUN = config.run;
const MEMORY = config.memory;
const errorMessage = new Function("f", "g", `return ${config.errorMessage};`);
const module = new WebAssembly.Module(fs.readFileSync(0));

const called = [];
class RuleBroken extends Error {}
function host(imp) {
  if (imp.module === config.error.module && imp.name === config.error.name) {
    return (f, g) => {
      throw new RuleBroken(errorMessage(f, g));
    };
  }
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
if (error instanceof RuleBroken) {
  fail(error.message);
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

// Node flushes stdout before it exits, as long as nothing calls
// `process.exit` after this.
const memory = new Uint8Array(exports[MEMORY].buffer);
process.stdout.write(`${JSON.stringify({ memory: memory.length })}\n`);
process.stdout.write(memory);
