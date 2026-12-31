//! A small test suite for the `wasm-bindgen` CLI command itself
//!
//! This test suite is intended to exercise functionality of the CLI in terms of
//! errors and such. It is not intended for comprehensive behavior testing, as
//! that should all be placed in the top-level `tests` directory for the
//! `wasm-bindgen` crate itself.
//!
//! Assertions about errors in `wasm-bindgen` or assertions about the output of
//! `wasm-bindgen` should all be placed in this test suite, however. Currently
//! it is largely based off actually running `cargo build` at test time which is
//! quite expensive, so it's recommended that this test suite doesn't become too
//! large!

mod diagnostics;
mod npm;
mod reference;
mod retptr;

use assert_cmd::Command;
use predicates::str;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::hash::DefaultHasher;
use std::hash::Hash;
use std::hash::Hasher;
use std::path::Path;
use std::path::PathBuf;
use std::sync::LazyLock;
use std::sync::Mutex;
use walrus::{ModuleConfig, RawCustomSection};
use wasmparser::Payload;

static TARGET_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    let mut dir = env::current_exe().unwrap();
    dir.pop(); // current exe
    if dir.ends_with("deps") {
        dir.pop();
    }
    dir.pop(); // debug and/or release
    dir
});

static REPO_ROOT: LazyLock<PathBuf> = LazyLock::new(|| {
    let mut repo_root = env::current_dir().unwrap();
    repo_root.pop(); // remove 'cli'
    repo_root.pop(); // remove 'crates'
    repo_root
});

// Every `Project` must have a unique name: the name keys its build dir, wasm
// artifact, and `pkg` output, all of which live under one shared target dir.
// Two projects sharing a name clobber each other when tests run in parallel.
static PROJECT_NAMES: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Mutex::default);

struct Project {
    root: PathBuf,
    name: String,
    deps: String,
    cargo_cmd: Command,
    target: String,
    built: bool,
}

impl Project {
    fn new(name: impl Into<String>) -> Project {
        let name = name.into();
        assert!(
            PROJECT_NAMES.lock().unwrap().insert(name.clone()),
            "duplicate Project name {name:?}: each test must use a unique name so \
             their build dirs and wasm artifacts don't collide in parallel",
        );
        let root = TARGET_DIR.join("cli-tests").join(&name);
        drop(fs::remove_dir_all(&root));
        fs::create_dir_all(&root).unwrap();
        let mut cargo_cmd = Command::new("cargo");
        cargo_cmd
            .current_dir(&root)
            .arg("build")
            .env("CARGO_TARGET_DIR", &*TARGET_DIR);
        Project {
            root,
            name,
            deps: "wasm-bindgen = { path = '{root}' }\n".to_owned(),
            cargo_cmd,
            target: "wasm32-unknown-unknown".to_owned(),
            built: false,
        }
    }

    /// Override the build target (defaults to `wasm32-unknown-unknown`).
    fn target(&mut self, target: impl Into<String>) -> &mut Project {
        self.target = target.into();
        self
    }

    fn file(&mut self, name: &str, contents: &str) -> &mut Project {
        let dst = self.root.join(name);
        fs::create_dir_all(dst.parent().unwrap()).unwrap();
        fs::write(&dst, contents).unwrap();
        self
    }

    fn file_link(&mut self, name: &str, src: &Path) -> &mut Project {
        let dst = self.root.join(name);
        fs::create_dir_all(dst.parent().unwrap()).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(src, &dst).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(src, &dst).unwrap();
        self
    }

    fn wasm_bindgen(&mut self, args: &str) -> anyhow::Result<PathBuf> {
        let wasm = self.build();
        run_wasm_bindgen(&wasm, &self.root.join("pkg"), args)
    }

    fn dep(&mut self, line: &str) -> &mut Project {
        self.deps.push_str(line);
        self.deps.push('\n');
        self
    }

    fn build(&mut self) -> PathBuf {
        if !self.built {
            if !self.root.join("Cargo.toml").is_file() {
                self.file(
                    "Cargo.toml",
                    &format!(
                        "
                        [package]
                        name = \"{}\"
                        authors = []
                        version = \"1.0.0\"
                        edition = '2021'

                        [dependencies]
                        {}

                        [lib]
                        crate-type = ['cdylib']

                        [workspace]

                        [profile.dev]
                        codegen-units = 1
                    ",
                        self.name,
                        self.deps.replace("{root}", REPO_ROOT.to_str().unwrap())
                    ),
                );
            }

            self.cargo_cmd.arg("--target").arg(&self.target);
            self.cargo_cmd.assert().success();

            self.built = true;
        }

        let mut built = TARGET_DIR.to_path_buf();
        built.push(&self.target);
        built.push("debug");
        built.push(&self.name);
        built.set_extension("wasm");

        built
    }
}

/// Run the `wasm-bindgen` CLI (in-process) against an already-built `wasm`
/// artifact, writing its output below `pkg_root` in a directory keyed by a
/// hash of `args` (so distinct flag combinations against the same artifact
/// don't clobber each other's output).
///
/// This is split out from [`Project::wasm_bindgen`] so callers that build
/// their `wasm` artifact some other way (e.g. as part of a batched Cargo
/// workspace shared across many tests, see `reference::REFERENCE_WORKSPACE`)
/// can reuse the exact same post-processing logic.
fn run_wasm_bindgen(wasm: &Path, pkg_root: &Path, args: &str) -> anyhow::Result<PathBuf> {
    let output = pkg_root.join({
        let mut hasher = DefaultHasher::new();
        args.hash(&mut hasher);
        hasher.finish().to_string()
    });
    fs::create_dir_all(&output).unwrap();
    wasm_bindgen_cli::wasm_bindgen::run_cli_with_args(
        [
            "wasm-bindgen".as_ref(),
            "--out-dir".as_ref(),
            output.as_os_str(),
            wasm.as_os_str(),
        ]
        .into_iter()
        .chain(args.split_whitespace().map(str::as_ref)),
    )?;
    Ok(output)
}

#[test]
fn version_useful() {
    Command::cargo_bin("wasm-bindgen")
        .unwrap()
        .arg("-V")
        .assert()
        .stdout(str::ends_with("\n"))
        .stdout(str::starts_with("wasm-bindgen "))
        .success();
}

#[test]
fn works_on_empty_project() {
    Project::new("works_on_empty_project")
        .file(
            "src/lib.rs",
            r#"
            "#,
        )
        .wasm_bindgen("")
        .unwrap();
}

#[test]
fn namespace_global_and_noglobal_works() {
    Project::new("namespace_global_and_noglobal_works")
        .file(
            "src/lib.rs",
            r#"
                use wasm_bindgen::prelude::*;
                #[wasm_bindgen(module = "fs")]
                extern "C" {
                    #[wasm_bindgen(js_namespace = window)]
                    fn t1();
                }
                #[wasm_bindgen]
                extern "C" {
                    #[wasm_bindgen(js_namespace = window)]
                    fn t2();
                }
                #[wasm_bindgen]
                pub fn test() {
                    t1();
                    t2();
                }
            "#,
        )
        .wasm_bindgen("")
        .unwrap();
}

#[test]
fn one_export_works() {
    Project::new("one_export_works")
        .file(
            "src/lib.rs",
            r#"
                use wasm_bindgen::prelude::*;
                #[wasm_bindgen]
                pub fn foo() {}
            "#,
        )
        .wasm_bindgen("")
        .unwrap();
}

/// A `experimental_generic_mono` import declared in an upstream crate must still bind
/// when that crate's `extern "C"` block contains *nothing else*.
///
/// The crate's `#[link_section = "__wasm_bindgen_unstable"]` AST metadata lives
/// in an rlib object file, and wasm-ld only pulls an archive member in if
/// something references one of its symbols. The monomorphised shim is
/// instantiated in the downstream crate's CGU, so it references nothing
/// upstream; without the anchoring descriptor export the member is dropped, the
/// AST entry goes missing, and the CLI fails with "generic import
/// monomorphisation references unknown shim".
///
/// This has to be a real two-crate build: a single-crate test cannot reproduce
/// it, since there is no archive member to drop. It also has to be a debug,
/// non-LTO build — `lto = true` merges everything and masks the problem
/// entirely, which is why this regressed without CI noticing.
#[test]
fn cross_crate_experimental_generic_mono_only_block() {
    let mut project = Project::new("cross_crate_experimental_generic_mono_only_block");
    project
        .dep("upstream_generic = { path = 'upstream_generic' }")
        .file(
            "upstream_generic/Cargo.toml",
            &format!(
                "
                    [package]
                    name = \"upstream_generic\"
                    authors = []
                    version = \"1.0.0\"
                    edition = '2021'

                    [dependencies]
                    wasm-bindgen = {{ path = '{repo}' }}
                ",
                repo = REPO_ROOT.display(),
            ),
        )
        // Nothing but the generic import: any non-generic import here would
        // emit its own descriptor export and anchor the member by accident,
        // hiding the bug this test exists to catch.
        .file(
            "upstream_generic/src/lib.rs",
            r#"
                use wasm_bindgen::prelude::*;
                #[wasm_bindgen]
                extern "C" {
                    #[wasm_bindgen(experimental_generic_mono)]
                    pub fn shared_log<T: wasm_bindgen::convert::IntoWasmAbi>(x: T);
                }
            "#,
        )
        .file(
            "src/lib.rs",
            r#"
                use wasm_bindgen::prelude::*;
                #[wasm_bindgen]
                pub fn go() {
                    upstream_generic::shared_log(1u32);
                    upstream_generic::shared_log("two");
                }
            "#,
        );

    let out_dir = project.wasm_bindgen("--target web").unwrap();
    let js =
        fs::read_to_string(out_dir.join("cross_crate_experimental_generic_mono_only_block.js"))
            .unwrap();

    // One manufactured shim per monomorphisation, each calling the upstream
    // import. `u32` crosses as a number, `&str` as a (ptr, len) pair.
    assert!(
        js.contains("shared_log(arg0 >>> 0)"),
        "missing per-mono binding for the u32 instantiation:\n{js}"
    );
    assert!(
        js.contains("shared_log(getStringFromWasm0(arg0, arg1))"),
        "missing per-mono binding for the &str instantiation:\n{js}"
    );

    // The anchoring descriptor export is interpreted and deleted by
    // `execute_exports`, so none of it may survive into the output.
    assert!(
        !js.contains("__wbindgen_describe"),
        "descriptor export leaked into the generated JS:\n{js}"
    );
}

/// The generated per-monomorphisation shim is expanded with call-site hygiene
/// into the user's own module, so every path it names must be fully qualified.
///
/// An unqualified `core::ptr::read` is shadowed by a user item called `core` in
/// that module, and the expansion then fails with `cannot find function read in
/// module core::ptr` — an error pointing at code the user never wrote, with no
/// hint that their own module is the cause. (A 2015-edition consumer would fail
/// even without the shadowing, since `core::` resolves relative to the crate
/// root there.)
///
/// `core` is the realistic case because the shim reaches for `ptr::read`, but the
/// same applies to any prelude crate name, so `alloc` and `std` are shadowed here
/// too to keep the whole expansion honest.
#[test]
fn experimental_generic_mono_shim_paths_survive_shadowing() {
    let mut project = Project::new("experimental_generic_mono_shim_paths_survive_shadowing");
    project.file(
        "src/lib.rs",
        r#"
            use wasm_bindgen::prelude::*;

            // User items shadowing the crate names the expansion relies on.
            mod core { pub mod ptr {} pub mod option {} }
            mod alloc {}
            mod std {}

            #[wasm_bindgen]
            extern "C" {
                // Covers the `WasmRet<..>`-returning shim shape.
                #[wasm_bindgen(experimental_generic_mono)]
                fn echo<T: wasm_bindgen::convert::IntoWasmAbi + wasm_bindgen::convert::FromWasmAbi>(x: T) -> T;
                // Covers the unit-returning shim shape, which builds its marker
                // call as a statement rather than a tail expression.
                #[wasm_bindgen(experimental_generic_mono)]
                fn sink<T: wasm_bindgen::convert::IntoWasmAbi>(x: T);
                // Covers the `slice_to_array` rewrite, which names both
                // `alloc::vec::Vec` (in the describe type) and `core::option::Option`
                // (in the ABI conversion for the `Option<&[T]>` shape).
                #[wasm_bindgen(experimental_generic_mono, slice_to_array)]
                fn take_slice<T: wasm_bindgen::convert::IntoWasmAbi>(xs: &[u32], t: T);
                #[wasm_bindgen(experimental_generic_mono, slice_to_array)]
                fn take_opt_slice<T: wasm_bindgen::convert::IntoWasmAbi>(xs: Option<&[u32]>, t: T);
            }

            #[wasm_bindgen]
            pub fn go() {
                let _ = echo(1u32);
                let _ = echo(1.5f64);
                sink(2u32);
                take_slice(&[1u32, 2], 3u32);
                take_opt_slice(None, 4u32);
                take_opt_slice(Some(&[5u32]), 6u32);
            }
        "#,
    );

    // A successful `cargo build` is the assertion: any unqualified path in the
    // generated shim resolves to one of the shadowing modules and fails to
    // compile.
    project.build();
}

/// The per-monomorphisation shim body performs unsafe operations (a `ptr::read`
/// of the descriptor tuple, and the call to the imported shim) inside a function
/// the macro declares `unsafe`.
///
/// `codegen.rs` relies on rustc suppressing `unsafe_op_in_unsafe_fn` — like most
/// lints — inside an external macro's expansion, so a downstream crate denying
/// that lint does not see it fire on code it did not write. That is an
/// assumption about rustc behaviour rather than something the expansion
/// controls, so pin it: if it ever stops holding, this fails at the point the
/// toolchain changes rather than in a user's bug report.
#[test]
fn experimental_generic_mono_unsafe_op_in_unsafe_fn() {
    let mut project = Project::new("experimental_generic_mono_unsafe_op_in_unsafe_fn");
    project.file(
        "src/lib.rs",
        r#"
            #![deny(unsafe_op_in_unsafe_fn)]

            use wasm_bindgen::prelude::*;

            #[wasm_bindgen]
            extern "C" {
                // Covers the `WasmRet<..>`-returning shim shape.
                #[wasm_bindgen(experimental_generic_mono)]
                fn echo<T: wasm_bindgen::convert::IntoWasmAbi + wasm_bindgen::convert::FromWasmAbi>(x: T) -> T;
                // Covers the unit-returning shim shape, which builds its marker
                // call as a statement rather than a tail expression.
                #[wasm_bindgen(experimental_generic_mono)]
                fn sink<T: wasm_bindgen::convert::IntoWasmAbi>(x: T);
                // Covers the `slice_to_array` rewrite, whose ABI conversion is
                // spliced into the same unsafe body.
                #[wasm_bindgen(experimental_generic_mono, slice_to_array)]
                fn take_slice<T: wasm_bindgen::convert::IntoWasmAbi>(xs: &[u32], t: T);
            }

            #[wasm_bindgen]
            pub fn go() {
                let _ = echo(1u32);
                let _ = echo(1.5f64);
                sink(2u32);
                take_slice(&[1u32, 2], 3u32);
            }
        "#,
    );

    // `#![deny(..)]` turns the lint into an error, so a successful build is the
    // assertion.
    project.build();
}

fn assert_no_placeholder_imports(wasm: &Path) {
    let module = ModuleConfig::new().parse_file(wasm).unwrap();
    let placeholder_imports: Vec<_> = module
        .imports
        .iter()
        .filter(|i| i.module == "__wbindgen_placeholder__")
        .map(|i| i.name.clone())
        .collect();
    assert!(
        placeholder_imports.is_empty(),
        "wasm32-wasip1 module has unresolved __wbindgen_placeholder__ imports: {placeholder_imports:?}"
    );
}

/// On WASI targets `wasm-bindgen` must emit panicking stubs rather than
/// `__wbindgen_placeholder__` imports, otherwise the resulting module cannot be
/// linked into a component. Build a crate exercising the codegen paths that
/// would emit those imports (an imported function, an exported function, and
/// `JsValue` traffic) and assert the module is free of any
/// `__wbindgen_placeholder__` imports.
#[test]
fn wasi_target_has_no_placeholder_imports() {
    let mut project = Project::new("wasi_target_has_no_placeholder_imports");
    let wasm = project
        .target("wasm32-wasip1")
        .file(
            "src/lib.rs",
            r#"
                use wasm_bindgen::prelude::*;
                #[wasm_bindgen]
                extern "C" {
                    fn alert(s: &str);
                    #[wasm_bindgen(js_namespace = console)]
                    fn log(v: &JsValue);
                }
                #[wasm_bindgen]
                pub fn greet(name: &str) {
                    alert(name);
                    log(&JsValue::from_str(name));
                }
            "#,
        )
        .build()
        .to_owned();

    assert_no_placeholder_imports(&wasm);
}

/// Same as above but for `panic = "unwind"`, which is supported on WASI and
/// pulls in `wasm-bindgen-futures`' unwinding `future_to_promise` and the
/// `__wbindgen_panic_error` placeholder import. These gates must also stub out
/// on WASI, otherwise the module either fails to link or fails to compile.
#[test]
fn wasi_target_has_no_placeholder_imports_panic_unwind() {
    let mut project = Project::new("wasi_target_has_no_placeholder_imports_panic_unwind");
    project
        .target("wasm32-wasip1")
        .dep("js-sys = { path = '{root}/crates/js-sys' }")
        .dep("wasm-bindgen-futures = { path = '{root}/crates/futures' }")
        .file(
            "src/lib.rs",
            r#"
                use wasm_bindgen::prelude::*;
                use js_sys::Promise;
                #[wasm_bindgen]
                pub fn make_promise() -> Promise {
                    wasm_bindgen_futures::future_to_promise(async { Ok(JsValue::UNDEFINED) })
                }
            "#,
        );
    project
        .cargo_cmd
        .env("RUSTUP_TOOLCHAIN", "nightly")
        .env("RUSTFLAGS", "-Cpanic=unwind")
        .arg("-Zbuild-std=std,panic_unwind");
    let wasm = project.build().to_owned();

    assert_no_placeholder_imports(&wasm);
}

/// Threads on memory64 (`wasm64-unknown-unknown`): the JS glue makes an `i64`
/// shared memory, on which each worker gets its own stack and TLS. One worker
/// awaits a future with its waker above 4 GiB and destroys itself with no
/// arguments, the other is destroyed by the leader.
#[test]
fn memory64_threads_run_in_node_workers() {
    let mut project = Project::new("memory64_threads_run_in_node_workers");
    project
        .target("wasm64-unknown-unknown")
        .dep("js-sys = { path = '{root}/crates/js-sys' }")
        .dep("wasm-bindgen-futures = { path = '{root}/crates/futures' }")
        .file(
            "src/lib.rs",
            r#"
                use std::cell::Cell;
                use wasm_bindgen::prelude::*;

                thread_local! {
                    static ID: Cell<u32> = const { Cell::new(0) };
                }

                #[wasm_bindgen]
                pub fn set_id(id: u32) {
                    ID.with(|c| c.set(id));
                }

                #[wasm_bindgen]
                pub fn get_id() -> u32 {
                    ID.with(Cell::get)
                }

                #[wasm_bindgen]
                pub fn squares(n: usize) -> Vec<f64> {
                    (0..n).map(|i| (i * i) as f64).collect()
                }

                #[wasm_bindgen]
                pub fn fill_low_heap() -> usize {
                    std::mem::forget(Vec::<u8>::with_capacity(1 << 32));
                    Box::into_raw(Box::new(0u8)) as usize
                }

                #[wasm_bindgen]
                pub async fn tick() {
                    let promise = js_sys::Promise::resolve(&JsValue::NULL);
                    wasm_bindgen_futures::JsFuture::from(promise).await.unwrap();
                }
            "#,
        );
    project
        .cargo_cmd
        .env("RUSTUP_TOOLCHAIN", "nightly")
        .env(
            "RUSTFLAGS",
            "-Ctarget-feature=+atomics,+bulk-memory,+mutable-globals \
             -Clink-args=--shared-memory \
             -Clink-args=--max-memory=8589934592 \
             -Clink-args=--import-memory \
             -Clink-args=--export=__wasm_init_tls \
             -Clink-args=--export=__tls_size \
             -Clink-args=--export=__tls_align \
             -Clink-args=--export=__tls_base",
        )
        .arg("-Zbuild-std=std,panic_abort");
    let out_dir = project.wasm_bindgen("--target web").unwrap();

    let js = fs::read_to_string(out_dir.join("memory64_threads_run_in_node_workers.js")).unwrap();
    assert!(
        js.contains("address:'i64'"),
        "the memory of the glue is not an i64 memory"
    );

    fs::write(
        out_dir.join("main.mjs"),
        r#"
            import { readFile } from 'node:fs/promises';
            import { Worker } from 'node:worker_threads';
            import init, { set_id, get_id, squares } from './memory64_threads_run_in_node_workers.js';

            const bytes = await readFile(new URL('./memory64_threads_run_in_node_workers_bg.wasm', import.meta.url));
            const module = await WebAssembly.compile(bytes);
            const wasm = await init({ module_or_path: module });
            set_id(1);

            async function run(id) {
                const worker = new Worker(new URL('./worker.mjs', import.meta.url), {
                    workerData: { module, memory: wasm.memory, id },
                });
                const timer = setTimeout(() => {
                    console.error(`worker ${id} timed out`);
                    process.exit(1);
                }, 30000);
                const reply = await new Promise((resolve, reject) => {
                    worker.once('message', resolve);
                    worker.once('error', reject);
                });
                clearTimeout(timer);
                await worker.terminate();
                return reply;
            }

            const self = await run(2);
            const follower = await run(3);
            wasm.__wbindgen_thread_destroy(follower.tls, follower.stack);

            console.log(JSON.stringify({
                main: get_id(),
                sum: squares(1000).reduce((a, b) => a + b, 0),
                worker: self.id,
                workerSum: self.sum,
                high: self.high,
                follower: follower.id,
            }));
        "#,
    )
    .unwrap();
    fs::write(
        out_dir.join("worker.mjs"),
        r#"
            import { parentPort, workerData } from 'node:worker_threads';
            import init, { set_id, get_id, squares, fill_low_heap, tick } from './memory64_threads_run_in_node_workers.js';

            const wasm = await init({ module_or_path: workerData.module, memory: workerData.memory });
            set_id(workerData.id);
            const id = get_id();
            if (workerData.id === 2) {
                const sum = squares(1000).reduce((a, b) => a + b, 0);
                const high = fill_low_heap() > 2 ** 32;
                await tick();
                wasm.__wbindgen_thread_destroy();
                parentPort.postMessage({ id, sum, high });
            } else {
                parentPort.postMessage({
                    id,
                    tls: Number(wasm.__tls_base.value),
                    stack: Number(wasm.__stack_alloc.value),
                });
            }
        "#,
    )
    .unwrap();

    Command::new("node")
        .arg("main.mjs")
        .current_dir(out_dir)
        .assert()
        .success()
        .stdout(
            "{\"main\":1,\"sum\":332833500,\"worker\":2,\"workerSum\":332833500,\"high\":true,\"follower\":3}\n",
        );
}

#[test]
fn bin_crate_works() {
    let out_dir = Project::new("bin_crate_works")
        .file(
            "src/main.rs",
            r#"
                use wasm_bindgen::prelude::*;
                #[wasm_bindgen]
                extern "C" {
                    #[wasm_bindgen(js_namespace = console)]
                    fn log(data: &str);
                }

                fn main() {
                    log("hello, world");
                }
            "#,
        )
        .file(
            "Cargo.toml",
            &format!(
                "
                    [package]
                    name = \"bin_crate_works\"
                    authors = []
                    version = \"1.0.0\"
                    edition = '2021'

                    [dependencies]
                    wasm-bindgen = {{ path = '{}' }}

                    [workspace]
                ",
                REPO_ROOT.display(),
            ),
        )
        .wasm_bindgen("--target nodejs")
        .unwrap();

    Command::new("node")
        .arg("bin_crate_works.js")
        .current_dir(out_dir)
        .assert()
        .success()
        .stdout("hello, world\n");
}

#[test]
fn bin_crate_works_without_name_section() {
    let mut project = Project::new("bin_crate_works_without_name_section");
    project
        .file(
            "src/main.rs",
            r#"
            use wasm_bindgen::prelude::*;
            #[wasm_bindgen]
            extern "C" {
                #[wasm_bindgen(js_namespace = console)]
                fn log(data: &str);
            }

            fn main() {
                log("hello, world");
            }
        "#,
        )
        .file(
            "Cargo.toml",
            &format!(
                "
                    [package]
                    name = \"bin_crate_works_without_name_section\"
                    authors = []
                    version = \"1.0.0\"
                    edition = '2021'

                    [dependencies]
                    wasm-bindgen = {{ path = '{}' }}

                    [workspace]
                ",
                REPO_ROOT.display(),
            ),
        );
    let wasm = &*project.build();

    // Remove the name section from the module.
    // This simulates a situation like #3362 where it fails to parse because one of
    // the names is too long.
    // Unfortunately, we can't use `walrus` to do this because it gives the name
    // section special treatment, so instead we use `wasmparser` directly.
    let mut contents = fs::read(wasm).unwrap();
    for payload in wasmparser::Parser::new(0).parse_all(&contents.clone()) {
        match payload.unwrap() {
            Payload::CustomSection(reader) if reader.name() == "name" => {
                /// Figures out how many bytes `x` will take up when encoded in
                /// unsigned LEB128.
                fn leb128_len(x: u32) -> usize {
                    match x {
                        0..=0x07f => 1,
                        0x80..=0x3fff => 2,
                        0x4000..=0x1fffff => 3,
                        0x200000..=0xfffffff => 4,
                        0x10000000..=0xffffffff => 5,
                    }
                }

                // Figure out the length of the section header.
                let header_len = 1 + leb128_len(reader.data().len() as u32);

                // Remove the section.
                contents.drain(reader.range().start - header_len..reader.range().end);
            }
            // Ignore everything else.
            _ => {}
        }
    }

    fs::write(wasm, contents).unwrap();

    // Then run wasm-bindgen on the result.
    let out_dir = project.wasm_bindgen("--target nodejs").unwrap();

    Command::new("node")
        .arg("bin_crate_works_without_name_section.js")
        .current_dir(out_dir)
        .assert()
        .success()
        .stdout("hello, world\n");
}

#[test]
fn init_target_web_instantiates_once() {
    let out_dir = Project::new("init_target_web_instantiates_once")
        .file(
            "src/lib.rs",
            r#"
            "#,
        )
        .wasm_bindgen("--target web")
        .unwrap();
    fs::write(
        out_dir.join("main.mjs"),
        r#"
            import { readFileSync } from 'node:fs';
            import init from './init_target_web_instantiates_once.js';

            let instantiations = 0;
            const instantiate = WebAssembly.instantiate;
            WebAssembly.instantiate = (bytes, imports) => {
                if ('./init_target_web_instantiates_once_bg.js' in imports) instantiations++;
                return instantiate(bytes, imports);
            };

            const bytes = readFileSync('./init_target_web_instantiates_once_bg.wasm');
            const failed = await init({ module_or_path: new Uint8Array([0, 1, 2, 3]) }).then(() => false, () => true);
            const [a, b] = await Promise.all([init({ module_or_path: bytes }), init({ module_or_path: bytes })]);
            const c = await init();
            console.log(JSON.stringify({ failed, instantiations, same: a === b && b === c }));
        "#,
    )
    .unwrap();

    Command::new("node")
        .arg("main.mjs")
        .current_dir(out_dir)
        .assert()
        .success()
        .stdout("{\"failed\":true,\"instantiations\":2,\"same\":true}\n");
}

#[test]
fn default_module_path_target_web() {
    let out_dir = Project::new("default_module_path_target_web")
        .file(
            "src/lib.rs",
            r#"
            "#,
        )
        .wasm_bindgen("--target web")
        .unwrap();

    let contents = fs::read_to_string(out_dir.join("default_module_path_target_web.js")).unwrap();
    assert!(contents.contains(
        "\
async function __wbg_init_once(module_or_path) {

    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (module_or_path === undefined) {
        module_or_path = new URL('default_module_path_target_web_bg.wasm', import.meta.url);
    }",
    ));
}

#[test]
fn default_module_path_target_no_modules() {
    let out_dir = Project::new("default_module_path_target_no_modules")
        .file(
            "src/lib.rs",
            r#"
            "#,
        )
        .wasm_bindgen("--target no-modules")
        .unwrap();

    let contents =
        fs::read_to_string(out_dir.join("default_module_path_target_no_modules.js")).unwrap();
    assert!(contents
        .contains("script_src = new URL(document.currentScript.src, location.href).toString();",));
    assert!(contents.contains("module_or_path = script_src.replace(",));
}

#[test]
fn omit_default_module_path_target_web() {
    let out_dir = Project::new("omit_default_module_path_target_web")
        .file(
            "src/lib.rs",
            r#"
            "#,
        )
        .wasm_bindgen("--target web --omit-default-module-path")
        .unwrap();

    let contents =
        fs::read_to_string(out_dir.join("omit_default_module_path_target_web.js")).unwrap();
    assert!(contents.contains(
        "\
async function __wbg_init_once(module_or_path) {

    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }


    const imports = __wbg_get_imports();",
    ));
}

#[test]
fn omit_default_module_path_target_no_modules() {
    let out_dir = Project::new("omit_default_module_path_target_no_modules")
        .file(
            "src/lib.rs",
            r#"
            "#,
        )
        .wasm_bindgen("--target no-modules --omit-default-module-path")
        .unwrap();

    let contents =
        fs::read_to_string(out_dir.join("omit_default_module_path_target_no_modules.js")).unwrap();
    assert!(contents.contains(
        "\
    async function __wbg_init_once(module_or_path) {

        if (module_or_path !== undefined) {
            if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
                ({module_or_path} = module_or_path)
            } else {
                console.warn('using deprecated parameters for the initialization function; pass a single object instead')
            }
        }


        const imports = __wbg_get_imports();",
    ));
}

#[test]
fn function_table_preserved() {
    Project::new("function_table_preserved")
        .file(
            "src/lib.rs",
            r#"
                use wasm_bindgen::prelude::*;

                #[wasm_bindgen]
                pub fn bar() {
                    Closure::wrap(Box::new(|| {}) as Box<dyn Fn()>);
                }
            "#,
        )
        .wasm_bindgen("")
        .unwrap();
}

#[test]
fn function_table_preserved_for_stack_closures() {
    Project::new("function_table_preserved_for_stack_closures")
        .file(
            "src/lib.rs",
            r#"
                use wasm_bindgen::prelude::*;

                #[wasm_bindgen]
                extern "C" {
                    fn take_closure(closure: &dyn Fn());
                }

                #[wasm_bindgen]
                pub extern fn pass_closure() {
                    take_closure(&|| {
                        // Noop, just ensure that the compilation succeeds.
                        // See https://github.com/wasm-bindgen/wasm-bindgen/issues/4119.
                    });
                }
            "#,
        )
        .wasm_bindgen("")
        .unwrap();
}

#[test]
fn constructor_cannot_return_option_struct() {
    Project::new("constructor_cannot_return_option_struct")
        .file(
            "src/lib.rs",
            r#"
                use wasm_bindgen::prelude::*;

                #[wasm_bindgen]
                pub struct Foo(());

                #[wasm_bindgen]
                impl Foo {
                    #[wasm_bindgen(constructor)]
                    pub fn new() -> Option<Foo> {
                        Some(Foo(()))
                    }
                }
            "#,
        )
        .wasm_bindgen("--target web")
        .unwrap_err();
}

/// The externref table management in `src/externref.rs` must not pull in any
/// panicking infrastructure in optimized builds: `RefCell::borrow_mut()`'s
/// `#[track_caller]` panic path materializes a `core::panic::Location`
/// (including the full source path string) in `.rodata`, which not even
/// `wasm-opt` can remove (data segments are never GC'd). With debug assertions
/// disabled no `externref.rs` location data may remain in the compiled wasm.
#[test]
fn externref_table_ops_have_no_panic_location_data() {
    let mut project = Project::new("externref_no_panic_location_data");
    project
        .file(
            "src/lib.rs",
            r#"
                use wasm_bindgen::prelude::*;
                #[wasm_bindgen]
                pub fn take(v: JsValue) -> JsValue {
                    v
                }
            "#,
        )
        .file(
            "Cargo.toml",
            &format!(
                "
                    [package]
                    name = \"externref_no_panic_location_data\"
                    authors = []
                    version = \"1.0.0\"
                    edition = '2021'

                    [dependencies]
                    wasm-bindgen = {{ path = '{}' }}

                    [lib]
                    crate-type = ['cdylib']

                    [workspace]

                    [profile.dev]
                    opt-level = 's'
                    debug = false
                    debug-assertions = false
                    overflow-checks = false
                    codegen-units = 1
                ",
                REPO_ROOT.display(),
            ),
        );
    let wasm = project.build().to_owned();

    let bytes = fs::read(&wasm).unwrap();
    let needle = b"src/externref.rs";
    assert!(
        !bytes.windows(needle.len()).any(|w| w == needle),
        "optimized wasm embeds panic location data for src/externref.rs"
    );
}

/// Shared Rust source for termination / reset-state tests.
const TERMINATION_LIB_RS: &str = r#"
                use wasm_bindgen::prelude::*;
                use wasm_bindgen::throw_str;

                #[wasm_bindgen(inline_js = "
                    export function js_throw_error() { throw new Error('JS import threw'); }
                    export function set_was_dropped(val) { globalThis.was_dropped = val; }
                    let _callback = null;
                    export function register_callback(f) { _callback = f; }
                    export function js_call_callback_with_catch() {
                        try { _callback(); } catch(e) {}
                    }
                ")]
                extern "C" {
                    fn js_throw_error();
                    fn set_was_dropped(val: bool);
                    fn register_callback(f: &JsValue);
                    fn js_call_callback_with_catch();
                }

                #[wasm_bindgen]
                pub fn setup_nested_unreachable() {
                    let closure: Closure<dyn Fn()> = Closure::own_assert_unwind_safe(|| {
                        trigger_unreachable();
                    });
                    register_callback(closure.as_ref());
                    closure.forget();
                }

                struct DropGuard;

                impl DropGuard {
                    fn new() -> Self {
                        set_was_dropped(false);
                        DropGuard
                    }
                }

                impl Drop for DropGuard {
                    fn drop(&mut self) {
                        set_was_dropped(true);
                    }
                }

                static mut COUNTER: u32 = 0;

                #[wasm_bindgen]
                pub fn increment_counter() -> u32 {
                    unsafe {
                        COUNTER += 1;
                        COUNTER
                    }
                }

                #[wasm_bindgen]
                pub fn get_counter() -> u32 {
                    unsafe { COUNTER }
                }

                #[wasm_bindgen]
                pub fn simple_add(a: u32, b: u32) -> u32 {
                    a + b
                }

                #[wasm_bindgen]
                pub fn trigger_unreachable() {
                    let _guard = DropGuard::new();
                    #[cfg(target_arch = "wasm32")]
                    unsafe { core::arch::wasm32::unreachable(); }
                }

                #[wasm_bindgen]
                pub fn trigger_panic() {
                    let _guard = DropGuard::new();
                    panic!("deliberate panic");
                }

                #[wasm_bindgen]
                pub fn trigger_throw_str() {
                    let _guard = DropGuard::new();
                    throw_str("deliberate throw_str");
                }

                #[wasm_bindgen]
                pub fn call_throwing_import() {
                    let _guard = DropGuard::new();
                    js_throw_error();
                }

                #[wasm_bindgen]
                pub fn call_throwing_import_indirect() {
                    let _guard = DropGuard::new();
                    let f = std::hint::black_box(js_throw_error as fn());
                    f();
                }

                #[wasm_bindgen]
                pub fn call_nested_unreachable() {
                    let _guard = DropGuard::new();
                    js_call_callback_with_catch();
                }
            "#;

#[test]
fn termination() {
    let mut project = Project::new("termination");
    project.file("src/lib.rs", TERMINATION_LIB_RS).file(
        "Cargo.toml",
        &format!(
            "
                    [package]
                    name = \"termination\"
                    authors = []
                    version = \"1.0.0\"
                    edition = '2021'

                    [dependencies]
                    wasm-bindgen = {{ path = '{}' }}

                    [lib]
                    crate-type = ['cdylib']

                    [workspace]

                    [profile.dev]
                    codegen-units = 1
                ",
            REPO_ROOT.display(),
        ),
    );

    // termination detection requires panic=unwind and nightly build-std
    project
        .cargo_cmd
        .env("RUSTUP_TOOLCHAIN", "nightly")
        .env("RUSTFLAGS", "-Cpanic=unwind")
        .arg("-Zbuild-std=std,panic_unwind");

    let out_dir = project.wasm_bindgen("--target nodejs").unwrap();

    // Write the Node.js test script into the output directory
    fs::write(
        out_dir.join("test_termination.js"),
        r#"
const { describe, it } = require('node:test');
const assert = require('node:assert/strict');

// Monkeypatch WebAssembly.Instance to capture the wasm exports (memory and
// __instance_terminated) before the generated JS module hides them.
let wasmExports = null;
const OrigInstance = WebAssembly.Instance;
WebAssembly.Instance = function(module, imports) {
    const instance = new OrigInstance(module, imports);
    wasmExports = instance.exports;
    return instance;
};

const wasm = require('./termination.js');
WebAssembly.Instance = OrigInstance;
function isTerminated() {
    const memory = new Int32Array(wasmExports.memory.buffer);
    const terminatedAddr = wasmExports.__instance_terminated.value;
    return memory[terminatedAddr / 4];
}

describe('termination', () => {
    it('basic functionality works', () => {
        assert.strictEqual(wasm.simple_add(2, 3), 5);
        assert.strictEqual(isTerminated(), 0);
    });

    it('panic is recoverable and drops locals', () => {
        assert.throws(() => wasm.trigger_panic(), (e) => {
            assert.match(e.message, /deliberate panic/);
            return true;
        });
        assert.strictEqual(isTerminated(), 0);
        assert.strictEqual(globalThis.was_dropped, true);
    });

    it('throw_str is recoverable and drops locals', () => {
        assert.throws(() => wasm.trigger_throw_str(), (e) => {
            assert.match(e.message, /deliberate throw_str/);
            return true;
        });
        assert.strictEqual(isTerminated(), 0);
        assert.strictEqual(globalThis.was_dropped, true);
    });

    it('JS import throw is recoverable and drops locals', () => {
        assert.throws(() => wasm.call_throwing_import(), (e) => {
            assert.match(e.message, /JS import threw/);
            return true;
        });
        assert.strictEqual(isTerminated(), 0);
        assert.strictEqual(globalThis.was_dropped, true);
    });

    it('JS import throw via indirect call is recoverable and drops locals', () => {
        assert.throws(() => wasm.call_throwing_import_indirect(), (e) => {
            assert.match(e.message, /JS import threw/);
            return true;
        });
        assert.strictEqual(isTerminated(), 0);
        assert.strictEqual(globalThis.was_dropped, true);
    });

    it('fatal error triggers termination without dropping locals', () => {
        assert.throws(() => wasm.trigger_unreachable(), (e) => {
            assert(e instanceof WebAssembly.RuntimeError, 'fatal error should be WebAssembly.RuntimeError');
            return true;
        });
        assert.strictEqual(isTerminated(), 1);
        assert.strictEqual(globalThis.was_dropped, false);
    });

    it('exports throw Module terminated after fatal error', () => {
        assert.strictEqual(isTerminated(), 1);
        assert.throws(() => wasm.simple_add(1, 2), (e) => {
            assert.match(e.message, /Module terminated/);
            return true;
        });
    });
});
"#,
    )
    .unwrap();

    Command::new("node")
        .arg("--test")
        .arg("test_termination.js")
        .current_dir(&out_dir)
        .assert()
        .success();

    // Test that JS can write to terminatedAddr from top-level code to
    // terminate the instance, and that exports then throw "Module terminated".
    fs::write(
        out_dir.join("test_js_terminate_toplevel.js"),
        r#"
const { describe, it } = require('node:test');
const assert = require('node:assert/strict');

let wasmExports = null;
const OrigInstance = WebAssembly.Instance;
WebAssembly.Instance = function(module, imports) {
    const instance = new OrigInstance(module, imports);
    wasmExports = instance.exports;
    return instance;
};

const wasm = require('./termination.js');
WebAssembly.Instance = OrigInstance;

describe('JS-initiated termination from top-level', () => {
    it('writing to terminatedAddr from JS makes exports throw Module terminated', () => {
        // Sanity: exports work before termination.
        assert.strictEqual(wasm.simple_add(2, 3), 5);

        // Terminate from JS by writing to the flag.
        const memory = new Int32Array(wasmExports.memory.buffer);
        const terminatedAddr = wasmExports.__instance_terminated.value;
        memory[terminatedAddr / 4] = 1;

        // Now every export should throw "Module terminated".
        assert.throws(() => wasm.simple_add(1, 2), (e) => {
            assert.match(e.message, /Module terminated/);
            return true;
        });
        assert.throws(() => wasm.trigger_panic(), (e) => {
            assert.match(e.message, /Module terminated/);
            return true;
        });
    });
});
"#,
    )
    .unwrap();

    Command::new("node")
        .arg("--test")
        .arg("test_js_terminate_toplevel.js")
        .current_dir(&out_dir)
        .assert()
        .success();

    // Test that setting the terminated flag from a JS import (inside a wasm
    // frame) prevents drop guards from running on the outer Rust frame.
    fs::write(
        out_dir.join("test_js_terminate_in_wasm.js"),
        r#"
const { describe, it } = require('node:test');
const assert = require('node:assert/strict');

let wasmExports = null;
const OrigInstance = WebAssembly.Instance;
WebAssembly.Instance = function(module, imports) {
    const instance = new OrigInstance(module, imports);
    wasmExports = instance.exports;
    return instance;
};

const wasm = require('./termination.js');
WebAssembly.Instance = OrigInstance;

function terminate() {
    const memory = new Int32Array(wasmExports.memory.buffer);
    const terminatedAddr = wasmExports.__instance_terminated.value;
    memory[terminatedAddr / 4] = 1;
}

describe('JS-initiated termination inside wasm frame', () => {
    it('setting terminated flag from JS import callback skips drop', () => {
        // Register a callback that sets the terminated flag and throws,
        // simulating a fatal condition detected from the JS side.
        wasm.setup_nested_unreachable();

        // call_nested_unreachable creates a DropGuard (sets was_dropped=false),
        // then calls js_call_callback_with_catch. The registered callback calls
        // trigger_unreachable which hits wasm unreachable — this sets the
        // terminated flag via the runtime. The outer DropGuard must NOT run.
        globalThis.was_dropped = undefined;
        assert.throws(() => wasm.call_nested_unreachable());
        assert.strictEqual(globalThis.was_dropped, false,
            'outer DropGuard must not have been dropped');

        // Verify the instance is now terminated.
        const memory = new Int32Array(wasmExports.memory.buffer);
        const terminatedAddr = wasmExports.__instance_terminated.value;
        assert.strictEqual(memory[terminatedAddr / 4], 1);

        // Further exports should throw Module terminated.
        assert.throws(() => wasm.simple_add(1, 2), (e) => {
            assert.match(e.message, /Module terminated/);
            return true;
        });
    });
});
"#,
    )
    .unwrap();

    Command::new("node")
        .arg("--test")
        .arg("test_js_terminate_in_wasm.js")
        .current_dir(&out_dir)
        .assert()
        .success();

    // Separate test file for nested unreachable: a Rust export calls a JS
    // import that calls back into wasm's trigger_unreachable inside a
    // try/catch. The outer Rust export's DropGuard must NOT be dropped.
    fs::write(
        out_dir.join("test_nested_unreachable.js"),
        r#"
const { describe, it } = require('node:test');
const assert = require('node:assert/strict');

const wasm = require('./termination.js');

describe('nested unreachable', () => {
    it('outer drop guard is not executed when inner call hits unreachable', () => {
        wasm.setup_nested_unreachable();
        assert.throws(() => wasm.call_nested_unreachable(), (e) => {
            assert(e instanceof WebAssembly.RuntimeError);
            assert.match(e.message, /unreachable/);
            return true;
        });
        assert.strictEqual(globalThis.was_dropped, false);
    });
});
"#,
    )
    .unwrap();

    Command::new("node")
        .arg("--test")
        .arg("test_nested_unreachable.js")
        .current_dir(&out_dir)
        .assert()
        .success();
}

/// Regression test for a `Task` leak in the futures executor: when a spawned
/// future panics during `poll`, the executor must drop the future (and
/// everything it owns) rather than leaving it alive via the
/// `Task -> Inner -> future -> Waker -> Rc<Task>` reference cycle. The panic
/// propagates out of the microtask that drives the first poll, so the Node
/// script installs an `uncaughtException` handler to observe it while checking
/// that the future's `DropGuard` ran.
#[test]
fn spawn_local_panic_frees_future() {
    let mut project = Project::new("spawn_local_panic_frees_future");
    project
        .file(
            "src/lib.rs",
            r#"
                use wasm_bindgen::prelude::*;
                use wasm_bindgen_futures::spawn_local;
                use std::future::Future;
                use std::pin::Pin;
                use std::task::{Context, Poll, Waker};

                #[wasm_bindgen(inline_js = "
                    export function set_was_dropped(v) { globalThis.was_dropped = v; }
                ")]
                extern "C" {
                    fn set_was_dropped(v: bool);
                }

                struct DropGuard;

                impl Drop for DropGuard {
                    fn drop(&mut self) {
                        set_was_dropped(true);
                    }
                }

                // Retains its own waker before panicking, forming the
                // `future -> Waker -> Rc<Task>` cycle that the single-threaded
                // executor would otherwise leak on a panicking poll.
                struct PanicFuture {
                    _guard: DropGuard,
                    waker: Option<Waker>,
                }

                impl Future for PanicFuture {
                    type Output = ();
                    fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<()> {
                        self.waker = Some(cx.waker().clone());
                        panic!("spawned future panic");
                    }
                }

                #[wasm_bindgen]
                pub fn spawn_panicking_future() {
                    set_was_dropped(false);
                    spawn_local(PanicFuture {
                        _guard: DropGuard,
                        waker: None,
                    });
                }
            "#,
        )
        .file(
            "Cargo.toml",
            &format!(
                "
                    [package]
                    name = \"spawn_local_panic_frees_future\"
                    authors = []
                    version = \"1.0.0\"
                    edition = '2021'

                    [dependencies]
                    wasm-bindgen = {{ path = '{root}' }}
                    wasm-bindgen-futures = {{ path = '{root}/crates/futures' }}

                    [lib]
                    crate-type = ['cdylib']

                    [workspace]

                    [profile.dev]
                    codegen-units = 1
                ",
                root = REPO_ROOT.display(),
            ),
        );

    // The leak fix matters when a poll unwinds, which requires building with
    // nightly build-std under `panic = "unwind"`.
    project
        .cargo_cmd
        .env("RUSTUP_TOOLCHAIN", "nightly")
        .env("RUSTFLAGS", "-Cpanic=unwind")
        .arg("-Zbuild-std=std,panic_unwind");

    let out_dir = project.wasm_bindgen("--target nodejs").unwrap();

    fs::write(
        out_dir.join("test_spawn_panic.js"),
        r#"
const assert = require('node:assert/strict');
const wasm = require('./spawn_local_panic_frees_future.js');

// The spawned future's panic propagates out of the microtask that drives its
// first poll, surfacing as an uncaught exception. That's expected here; record
// it and swallow only that specific panic so the process keeps running.
let sawPanic = false;
process.on('uncaughtException', (e) => {
    const msg = (e && e.message) || String(e);
    if (/spawned future panic/.test(msg)) {
        sawPanic = true;
    } else {
        throw e;
    }
});

wasm.spawn_panicking_future();

// A macrotask runs after the microtask queue, so by now the spawned task has
// been polled (and panicked).
setTimeout(() => {
    try {
        assert.ok(sawPanic, 'expected the spawned future to panic');
        assert.strictEqual(
            globalThis.was_dropped,
            true,
            'spawned future must be dropped after a panicking poll, not leaked',
        );
        console.log('PASS');
        process.exit(0);
    } catch (e) {
        console.error(e);
        process.exit(1);
    }
}, 50);
"#,
    )
    .unwrap();

    Command::new("node")
        .arg("test_spawn_panic.js")
        .current_dir(&out_dir)
        .assert()
        .success()
        .stdout(str::contains("PASS"));
}

#[test]
fn termination_reset_state() {
    let mut project = Project::new("termination_reset_state");
    project.file("src/lib.rs", TERMINATION_LIB_RS).file(
        "Cargo.toml",
        &format!(
            "
                    [package]
                    name = \"termination_reset_state\"
                    authors = []
                    version = \"1.0.0\"
                    edition = '2021'

                    [dependencies]
                    wasm-bindgen = {{ path = '{}' }}

                    [lib]
                    crate-type = ['cdylib']

                    [workspace]

                    [profile.dev]
                    codegen-units = 1
                ",
            REPO_ROOT.display(),
        ),
    );

    // termination detection requires panic=unwind and nightly build-std
    project
        .cargo_cmd
        .env("RUSTUP_TOOLCHAIN", "nightly")
        .env("RUSTFLAGS", "-Cpanic=unwind")
        .arg("-Zbuild-std=std,panic_unwind");

    let out_dir = project
        .wasm_bindgen("--target nodejs --experimental-reset-state-function")
        .unwrap();

    fs::write(
        out_dir.join("test_reset_state.js"),
        r#"
const { describe, it } = require('node:test');
const assert = require('node:assert/strict');

// Monkeypatch WebAssembly.Instance to capture the wasm exports (memory and
// __instance_terminated) before the generated JS module hides them.
let wasmExports = null;
const OrigInstance = WebAssembly.Instance;
WebAssembly.Instance = function(module, imports) {
    const instance = new OrigInstance(module, imports);
    wasmExports = instance.exports;
    return instance;
};

const wasm = require('./termination_reset_state.js');
function isTerminated() {
    const memory = new Int32Array(wasmExports.memory.buffer);
    const terminatedAddr = wasmExports.__instance_terminated.value;
    return memory[terminatedAddr / 4];
}

describe('termination with reset state', () => {
    it('basic functionality works', () => {
        assert.strictEqual(wasm.simple_add(2, 3), 5);
        assert.strictEqual(isTerminated(), 0);
    });

    it('counter state is preserved across normal calls', () => {
        assert.strictEqual(wasm.get_counter(), 0);
        assert.strictEqual(wasm.increment_counter(), 1);
        assert.strictEqual(wasm.increment_counter(), 2);
        assert.strictEqual(wasm.get_counter(), 2);
    });

    it('panic is recoverable and preserves counter state', () => {
        assert.throws(() => wasm.trigger_panic(), (e) => {
            assert.match(e.message, /deliberate panic/);
            return true;
        });
        assert.strictEqual(isTerminated(), 0);
        assert.strictEqual(globalThis.was_dropped, true);
        // Counter preserved across recoverable error.
        assert.strictEqual(wasm.get_counter(), 2);
    });

    it('throw_str is recoverable and preserves counter state', () => {
        assert.strictEqual(wasm.increment_counter(), 3);
        assert.throws(() => wasm.trigger_throw_str(), (e) => {
            assert.match(e.message, /deliberate throw_str/);
            return true;
        });
        assert.strictEqual(isTerminated(), 0);
        assert.strictEqual(globalThis.was_dropped, true);
        assert.strictEqual(wasm.get_counter(), 3);
    });

    it('JS import throw is recoverable and preserves counter state', () => {
        assert.throws(() => wasm.call_throwing_import(), (e) => {
            assert.match(e.message, /JS import threw/);
            return true;
        });
        assert.strictEqual(isTerminated(), 0);
        assert.strictEqual(globalThis.was_dropped, true);
        assert.strictEqual(wasm.get_counter(), 3);
    });

    it('JS import throw via indirect call is recoverable and preserves counter state', () => {
        assert.throws(() => wasm.call_throwing_import_indirect(), (e) => {
            assert.match(e.message, /JS import threw/);
            return true;
        });
        assert.strictEqual(isTerminated(), 0);
        assert.strictEqual(globalThis.was_dropped, true);
        assert.strictEqual(wasm.get_counter(), 3);
    });

    it('fatal error triggers termination without dropping locals', () => {
        assert.throws(() => wasm.trigger_unreachable(), (e) => {
            assert(e instanceof WebAssembly.RuntimeError, 'fatal error should be WebAssembly.RuntimeError');
            return true;
        });
        assert.strictEqual(isTerminated(), 1);
        assert.strictEqual(globalThis.was_dropped, false);
    });

    it('after fatal error, next call throws "Module terminated"', () => {
        assert.strictEqual(isTerminated(), 1);
        // Without --abort-reinit, calling an export after termination should throw.
        assert.throws(() => wasm.get_counter(), (e) => {
            assert.match(e.message, /Module terminated/);
            return true;
        });
    });

    it('manual reset via __wbg_reset_state() works', () => {
        assert.strictEqual(isTerminated(), 1);
        wasm.__wbg_reset_state();
        assert.strictEqual(isTerminated(), 0);
        assert.strictEqual(wasm.get_counter(), 0, 'counter should be reset to zero');
        assert.strictEqual(wasm.simple_add(2, 3), 5);
    });

    it('counter works from scratch after reset', () => {
        assert.strictEqual(wasm.increment_counter(), 1);
        assert.strictEqual(wasm.increment_counter(), 2);
        assert.strictEqual(wasm.get_counter(), 2);
    });

    it('recoverable errors still work after a reset', () => {
        assert.throws(() => wasm.trigger_panic(), (e) => {
            assert.match(e.message, /deliberate panic/);
            return true;
        });
        assert.strictEqual(isTerminated(), 0);
        assert.strictEqual(globalThis.was_dropped, true);
        // Counter preserved across recoverable error after reset.
        assert.strictEqual(wasm.get_counter(), 2);
    });

    it('JS-initiated termination throws "Module terminated" on next call', () => {
        assert.strictEqual(wasm.increment_counter(), 3);

        // Terminate from JS by writing to the flag.
        const memory = new Int32Array(wasmExports.memory.buffer);
        const terminatedAddr = wasmExports.__instance_terminated.value;
        memory[terminatedAddr / 4] = 1;

        // Next call should throw — needs explicit reset.
        assert.throws(() => wasm.get_counter(), (e) => {
            assert.match(e.message, /Module terminated/);
            return true;
        });
    });

    it('nested unreachable terminates and throws on next call', () => {
        // Ensure module is not terminated from previous tests
        if (isTerminated()) {
            wasm.__wbg_reset_state();
        }
        wasm.setup_nested_unreachable();
        assert.strictEqual(wasm.increment_counter(), 1);

        globalThis.was_dropped = undefined;
        assert.throws(() => wasm.call_nested_unreachable());
        assert.strictEqual(globalThis.was_dropped, false,
            'outer DropGuard must not have been dropped');
        assert.strictEqual(isTerminated(), 1);

        // Next call should throw — needs explicit reset.
        assert.throws(() => wasm.get_counter(), (e) => {
            assert.match(e.message, /Module terminated/);
            return true;
        });
    });

    it('multiple fatal errors require explicit reset each time', () => {
        // Ensure module is not terminated from previous tests
        if (isTerminated()) {
            wasm.__wbg_reset_state();
        }
        for (let i = 0; i < 3; i++) {
            // Build up counter state.
            assert.strictEqual(wasm.increment_counter(), 1);
            assert.strictEqual(wasm.increment_counter(), 2);

            assert.throws(() => wasm.trigger_unreachable(), (e) => {
                assert(e instanceof WebAssembly.RuntimeError);
                return true;
            });
            assert.strictEqual(isTerminated(), 1);

            // Next call throws without explicit reset.
            assert.throws(() => wasm.get_counter(), (e) => {
                assert.match(e.message, /Module terminated/);
                return true;
            });

            // Explicitly reset.
            wasm.__wbg_reset_state();
            assert.strictEqual(isTerminated(), 0);
            assert.strictEqual(wasm.get_counter(), 0, `cycle ${i}: counter should be reset`);
        }
    });
});
"#,
    )
    .unwrap();

    Command::new("node")
        .arg("--test")
        .arg("test_reset_state.js")
        .current_dir(&out_dir)
        .assert()
        .success();
}

// Lib used for the abort handler and reinit tests — extends TERMINATION_LIB_RS
// with handler setup exports.
const HANDLER_LIB_RS: &str = r#"
    use wasm_bindgen::prelude::*;
    use wasm_bindgen::throw_str;

    #[wasm_bindgen(inline_js = "
        export function js_throw_error() { throw new Error('JS import threw'); }
        export function set_was_dropped(val) { globalThis.was_dropped = val; }
        export function get_js_error() { return new Error('A JS error!'); }
        let _callback = null;
        export function register_callback(f) { _callback = f; }
        export function js_call_callback_with_catch() {
            try { _callback(); } catch(e) {}
        }
    ")]
    extern "C" {
        fn js_throw_error();
        fn set_was_dropped(val: bool);
        fn register_callback(f: &JsValue);
        fn js_call_callback_with_catch();
        fn get_js_error() -> JsValue;
    }

    #[wasm_bindgen(js_namespace = console)]
    extern "C" {
        fn log(data: &str);
    }

    struct DropGuard;
    impl DropGuard {
        fn new() -> Self { set_was_dropped(false); DropGuard }
    }
    impl Drop for DropGuard {
        fn drop(&mut self) { set_was_dropped(true); }
    }

    static mut COUNTER: u32 = 0;

    #[wasm_bindgen]
    pub fn get_counter() -> u32 { unsafe { COUNTER } }

    #[wasm_bindgen]
    pub fn increment_counter() -> u32 {
        unsafe { COUNTER += 1; COUNTER }
    }

    #[wasm_bindgen]
    pub fn simple_add(a: u32, b: u32) -> u32 { a + b }

    #[wasm_bindgen]
    pub fn trigger_unreachable() {
        let _guard = DropGuard::new();
        #[cfg(target_arch = "wasm32")]
        unsafe { core::arch::wasm32::unreachable(); }
    }

    #[wasm_bindgen]
    pub fn trigger_nested_unreachable() {
        let closure: Closure<dyn Fn()> = Closure::own_assert_unwind_safe(|| {
            trigger_unreachable();
        });
        register_callback(closure.as_ref());
        closure.forget();
        // log("This should  happen");
        js_call_callback_with_catch();
        // log("This shouldn't happen");
    }

    #[wasm_bindgen]
    pub fn trigger_panic() {
        let _guard = DropGuard::new();
        panic!("deliberate panic");
    }

    #[wasm_bindgen]
    pub fn call_throwing_import() {
        let _guard = DropGuard::new();
        js_throw_error();
    }

    #[wasm_bindgen]
    pub fn call_throw_val() {
        let val = get_js_error();
        wasm_bindgen::throw_val(val);
    }

    // --- abort handler ---

    #[no_mangle]
    pub static mut __abort_called: u32 = 0;

    fn on_abort() {
        unsafe { __abort_called = 1; }
    }

    fn on_abort_with_reinit() {
        unsafe { __abort_called = 1; }
        wasm_bindgen::handler::schedule_reinit();
    }

    /// Returns true if no previous handler was registered (first registration),
    /// false if one was already set (returned Some).
    #[wasm_bindgen]
    pub fn setup_abort_handler() -> bool {
        wasm_bindgen::handler::set_on_abort(on_abort).is_none()
    }

    /// Sets an abort handler that also calls schedule_reinit().
    #[wasm_bindgen]
    pub fn setup_abort_reinit_handler() -> bool {
        wasm_bindgen::handler::set_on_abort(on_abort_with_reinit).is_none()
    }

    #[wasm_bindgen]
    pub fn signal_reinit() {
        wasm_bindgen::handler::schedule_reinit();
    }
"#;

/// Builds the abort-handler test project, writes a `node:test` harness wrapping
/// `describe_body`, and asserts it passes. Each test must pass a unique `name`
/// so their build dirs, wasm artifacts, and `pkg` output don't collide when run
/// in parallel.
fn run_abort_handler_test(
    name: &str,
    wasm_bindgen_args: &str,
    build_std_unwind: bool,
    describe_body: &str,
) {
    let mut project = Project::new(name);
    project.file("src/lib.rs", HANDLER_LIB_RS).file(
        "Cargo.toml",
        &format!(
            "
                [package]
                name = \"{name}\"
                authors = []
                version = \"1.0.0\"
                edition = '2021'

                [dependencies]
                wasm-bindgen = {{ path = '{repo}' }}

                [lib]
                crate-type = ['cdylib']

                [workspace]

                [profile.dev]
                codegen-units = 1
            ",
            repo = REPO_ROOT.display(),
        ),
    );

    if build_std_unwind {
        // panic=unwind + nightly build-std required for EH catch wrappers
        project
            .cargo_cmd
            .env("RUSTUP_TOOLCHAIN", "nightly")
            .env("RUSTFLAGS", "-Cpanic=unwind")
            .arg("-Zbuild-std=std,panic_unwind");
    }

    let out_dir = project.wasm_bindgen(wasm_bindgen_args).unwrap();

    // Read __abort_called flag directly from linear memory after termination —
    // JS-level exports are blocked but the buffer is still readable.
    let preamble = format!(
        r#"
const {{ describe, it }} = require('node:test');
const assert = require('node:assert/strict');

let wasmExports = null;
const OrigInstance = WebAssembly.Instance;
WebAssembly.Instance = function(module, imports) {{
    const instance = new OrigInstance(module, imports);
    wasmExports = instance.exports;
    return instance;
}};
const wasm = require('./{name}.js');
WebAssembly.Instance = OrigInstance;

function abortCalled() {{
    const addr = wasmExports.__abort_called.value;
    return new Int32Array(wasmExports.memory.buffer)[addr / 4] !== 0;
}}
function isTerminated() {{
    const addr = wasmExports.__instance_terminated.value;
    return new Int32Array(wasmExports.memory.buffer)[addr / 4] !== 0;
}}
"#
    );
    fs::write(
        out_dir.join("test_abort_handler.js"),
        format!("{preamble}{describe_body}"),
    )
    .unwrap();

    Command::new("node")
        .arg("--test")
        .arg("test_abort_handler.js")
        .current_dir(&out_dir)
        .assert()
        .success();
}

#[test]
fn termination_abort_handler_unwind_panic() {
    run_abort_handler_test(
        "termination_abort_handler_unwind_panic",
        "--target nodejs",
        true,
        r#"
describe('abort handler', () => {
    it('set_on_abort returns true with panic=unwind', () => {
        assert.strictEqual(wasm.setup_abort_handler(), true);
    });

    it('handler not called before any fatal error', () => {
        assert.strictEqual(abortCalled(), false);
    });

    it('recoverable panic does not fire the handler', () => {
        assert.throws(() => wasm.trigger_panic(), /deliberate panic/);
        assert.strictEqual(abortCalled(), false);
    });

    it('recoverable JS import throw does not fire the handler', () => {
        assert.throws(() => wasm.call_throwing_import(), /JS import threw/);
        assert.strictEqual(abortCalled(), false);
    });

    it('unreachable fires the handler and terminates the instance', () => {
        assert.throws(() => wasm.trigger_unreachable(), (e) => {
            assert.ok(e instanceof WebAssembly.RuntimeError);
            return true;
        });
        assert.strictEqual(abortCalled(), true);
        assert.strictEqual(isTerminated(), true);
    });

    it('all exports blocked after termination', () => {
        assert.throws(() => wasm.simple_add(1, 2), /Module terminated/);
    });
});
"#,
    );
}

#[test]
fn termination_abort_handler_unwind_abort1() {
    run_abort_handler_test(
        "termination_abort_handler_unwind_abort1",
        "--target nodejs --force-enable-abort-handler",
        false,
        r#"
describe('abort handler', () => {
    it('set_on_abort returns true with panic=unwind', () => {
        assert.strictEqual(wasm.setup_abort_handler(), true);
    });

    it('handler not called before any fatal error', () => {
        assert.strictEqual(abortCalled(), false);
    });

    it('throw_val doesnt fire the handler', () => {
        assert.throws(() => wasm.call_throw_val(), /A JS error/);
        assert.strictEqual(abortCalled(), false);
        assert.strictEqual(isTerminated(), false);
    });

    it('unreachable fires the handler and terminates the instance', () => {
        assert.throws(() => wasm.trigger_unreachable(), (e) => {
            assert.ok(e instanceof WebAssembly.RuntimeError);
            return true;
        });
        assert.strictEqual(abortCalled(), true);
        assert.strictEqual(isTerminated(), true);
    });

    it('all exports blocked after termination', () => {
        assert.throws(() => wasm.simple_add(1, 2), /Module terminated/);
    });
});
"#,
    );
}

#[test]
fn termination_abort_handler_unwind_abort2() {
    run_abort_handler_test(
        "termination_abort_handler_unwind_abort2",
        "--target nodejs --force-enable-abort-handler",
        false,
        r#"
describe('abort handler', () => {
    it('set_on_abort returns true with panic=unwind', () => {
        assert.strictEqual(wasm.setup_abort_handler(), true);
    });

    it('handler not called before any fatal error', () => {
        assert.strictEqual(abortCalled(), false);
    });

    it('JS import throw fires the handler and terminates the instance', () => {
        // Under panic=abort, every JS import throw is a critical error: the
        // catch wrapper calls out to `__wbindgen_rethrow_critical`, which
        // rethrows the original error wrapped in
        // `new Error("Critical error", { cause })`.
        assert.throws(() => wasm.call_throwing_import(), (e) => {
            assert.match(e.message, /Critical error/);
            assert.match(e.cause.message, /JS import threw/);
            return true;
        });
        assert.strictEqual(abortCalled(), true);
        assert.strictEqual(isTerminated(), true);
    });

    it('all exports blocked after termination', () => {
        assert.throws(() => wasm.simple_add(1, 2), /Module terminated/);
    });
});
"#,
    );
}

#[test]
fn termination_abort_handler_unwind_abort3() {
    run_abort_handler_test(
        "termination_abort_handler_unwind_abort3",
        "--target nodejs --force-enable-abort-handler",
        false,
        r#"
describe('abort handler', () => {
    it('set_on_abort returns true with panic=unwind', () => {
        assert.strictEqual(wasm.setup_abort_handler(), true);
    });

    it('Trigger nested unreachable', () => {
        assert.throws(() => wasm.trigger_nested_unreachable(), /unreachable/);
        assert.strictEqual(abortCalled(), true);
        assert.strictEqual(isTerminated(), true);
    });

    it('all exports blocked after termination', () => {
        assert.throws(() => wasm.simple_add(1, 2), /Module terminated/);
    });
});
"#,
    );
}

#[test]
fn termination_reinit() {
    let mut project = Project::new("termination_reinit");
    project.file("src/lib.rs", HANDLER_LIB_RS).file(
        "Cargo.toml",
        &format!(
            "
                [package]
                name = \"termination_reinit\"
                authors = []
                version = \"1.0.0\"
                edition = '2021'

                [dependencies]
                wasm-bindgen = {{ path = '{}' }}

                [lib]
                crate-type = ['cdylib']

                [workspace]

                [profile.dev]
                codegen-units = 1
            ",
            REPO_ROOT.display(),
        ),
    );

    project
        .cargo_cmd
        .env("RUSTUP_TOOLCHAIN", "nightly")
        .env("RUSTFLAGS", "-Cpanic=unwind")
        .arg("-Zbuild-std=std,panic_unwind");

    let out_dir = project
        .wasm_bindgen("--target nodejs --experimental-reset-state-function")
        .unwrap();

    fs::write(
        out_dir.join("test_reinit.js"),
        r#"
const { describe, it } = require('node:test');
const assert = require('node:assert/strict');

// Monkeypatch WebAssembly.Instance to capture the wasm exports (memory and
// __instance_terminated) before the generated JS module hides them.
let wasmExports = null;
let instanceCount = 0;
const OrigInstance = WebAssembly.Instance;
WebAssembly.Instance = function(module, imports) {
    instanceCount++;
    const instance = new OrigInstance(module, imports);
    wasmExports = instance.exports;
    return instance;
};
const wasm = require('./termination_reinit.js');
assert.strictEqual(instanceCount, 1, 'one instance on load');

function isTerminated() {
    const memory = new Int32Array(wasmExports.memory.buffer);
    const terminatedAddr = wasmExports.__instance_terminated.value;
    return memory[terminatedAddr / 4];
}

describe('reinit handler', () => {
    it('signal_reinit then export call creates a new instance', () => {
        wasm.signal_reinit();
        assert.strictEqual(wasm.simple_add(1, 2), 3);
        assert.strictEqual(instanceCount, 2);
    });

    it('reinit resets statics — counter resets to 0', () => {
        // Bump counter so we can prove it resets on reinit.
        wasm.increment_counter();
        wasm.increment_counter();
        // Counter is now > 1 on old instance.
        assert.ok(wasm.get_counter() > 1);
        wasm.signal_reinit();
        wasm.simple_add(0, 0); // __wbg_reset_state -> new instance
        // New instance: statics reset to 0.
        assert.strictEqual(wasm.get_counter(), 0, 'fresh instance: counter reset to 0');
        assert.strictEqual(instanceCount, 3);
    });

    it('counter persists without reinit signal', () => {
        if (isTerminated()) {
            wasm.__wbg_reset_state();
        }
        wasm.increment_counter();
        wasm.increment_counter();
        wasm.increment_counter();
        assert.strictEqual(wasm.get_counter(), 3);
        // No reinit — counter stays at 3.
        wasm.simple_add(0, 0);
        assert.strictEqual(wasm.get_counter(), 3);
    });

    it('multiple reinit cycles each produce a fresh instance with counter=0', () => {
        if (isTerminated()) {
            wasm.__wbg_reset_state();
        }
        const startInstances = instanceCount;
        for (let i = 0; i < 3; i++) {
            // Bump counter to prove it resets.
            wasm.increment_counter();
            wasm.increment_counter();
            wasm.signal_reinit();
            wasm.simple_add(0, 0);
            assert.strictEqual(instanceCount, startInstances + i + 1);
            // Each new instance: counter reset to 0.
            assert.strictEqual(wasm.get_counter(), 0);
        }
    });

    it('hard abort terminates instance and requires explicit reset', () => {
        if (isTerminated()) {
            wasm.__wbg_reset_state();
        }
        assert.throws(() => wasm.trigger_unreachable(), (e) => {
            assert.ok(e instanceof WebAssembly.RuntimeError);
            return true;
        });
        assert.throws(() => wasm.simple_add(1, 2), (e) => {
            assert.match(e.message, /Module terminated/);
            return true;
        });
        wasm.__wbg_reset_state();
        assert.strictEqual(wasm.simple_add(1, 2), 3);
    });

    it('host-initiated termination with abort-reinit handler auto-reinits', () => {
        if (isTerminated()) {
            wasm.__wbg_reset_state();
        }
        // Set up an abort handler that calls schedule_reinit().
        wasm.setup_abort_reinit_handler();
        wasm.increment_counter();
        wasm.increment_counter();
        assert.ok(wasm.get_counter() > 1);

        const prevInstances = instanceCount;

        // Terminate from JS by writing to the flag.
        const memory = new Int32Array(wasmExports.memory.buffer);
        const terminatedAddr = wasmExports.__instance_terminated.value;
        memory[terminatedAddr / 4] = 1;

        // Next call should trigger: abort hook -> schedule_reinit() -> reset_state.
        assert.strictEqual(wasm.simple_add(1, 2), 3);
        assert.strictEqual(instanceCount, prevInstances + 1, 'new instance created');
        // Counter reset to 0.
        assert.strictEqual(wasm.get_counter(), 0, 'fresh instance after host-initiated reinit');
    });
});
"#,
    )
    .unwrap();

    Command::new("node")
        .arg("--test")
        .arg("test_reinit.js")
        .current_dir(&out_dir)
        .assert()
        .success();
}

/// Tests that schedule_reinit() auto-detects without --experimental-reset-state-function.
/// Uses the same HANDLER_LIB_RS which calls schedule_reinit() via signal_reinit(), so
/// the __wbindgen_reinit intrinsic is linked, triggering auto-emission of the
/// private __wbg_reset_state function.
#[test]
fn termination_reinit_auto_detect() {
    let mut project = Project::new("termination_reinit_auto_detect");
    project.file("src/lib.rs", HANDLER_LIB_RS);
    project.file(
        ".cargo/config.toml",
        &format!(
            "
            [patch.crates-io]
            wasm-bindgen = {{ path = '{}' }}

            [profile.dev]
            panic = 'unwind'
            codegen-units = 1
            ",
            REPO_ROOT.display(),
        ),
    );

    project
        .cargo_cmd
        .env("RUSTUP_TOOLCHAIN", "nightly")
        .env("RUSTFLAGS", "-Cpanic=unwind")
        .arg("-Zbuild-std=std,panic_unwind");

    // No --experimental-reset-state-function — reinit is auto-detected.
    let out_dir = project.wasm_bindgen("--target nodejs").unwrap();

    fs::write(
        out_dir.join("test_reinit_auto.js"),
        r#"
const { describe, it } = require('node:test');
const assert = require('node:assert/strict');

let instanceCount = 0;
const OrigInstance = WebAssembly.Instance;
WebAssembly.Instance = function(module, imports) {
    instanceCount++;
    return new OrigInstance(module, imports);
};
const wasm = require('./termination_reinit_auto_detect.js');
assert.strictEqual(instanceCount, 1, 'one instance on load');

describe('reinit auto-detection (no --experimental-reset-state-function)', () => {
    it('signal_reinit + call creates a new instance', () => {
        wasm.signal_reinit();
        assert.strictEqual(wasm.simple_add(1, 2), 3);
        assert.strictEqual(instanceCount, 2);
    });

    it('reinit resets counter to 0', () => {
        wasm.increment_counter();
        wasm.increment_counter();
        assert.ok(wasm.get_counter() > 1);
        wasm.signal_reinit();
        wasm.simple_add(0, 0);
        assert.strictEqual(wasm.get_counter(), 0, 'counter reset to 0');
        assert.strictEqual(instanceCount, 3);
    });

    it('abort handler calling schedule_reinit() auto-recovers on next call', () => {
        wasm.setup_abort_reinit_handler();
        wasm.increment_counter();
        const prevInstances = instanceCount;

        assert.throws(() => wasm.trigger_unreachable(), (e) => {
            assert.ok(e instanceof WebAssembly.RuntimeError);
            return true;
        });
        // Abort hook called schedule_reinit(), so next call auto-reinits.
        assert.strictEqual(wasm.simple_add(1, 2), 3);
        assert.strictEqual(instanceCount, prevInstances + 1, 'new instance created');
        assert.strictEqual(wasm.get_counter(), 0, 'fresh instance');
    });

    it('__wbg_reset_state is NOT publicly exported', () => {
        assert.strictEqual(wasm.__wbg_reset_state, undefined);
    });
});
"#,
    )
    .unwrap();

    Command::new("node")
        .arg("--test")
        .arg("test_reinit_auto.js")
        .current_dir(&out_dir)
        .assert()
        .success();
}

/// Tests that schedule_reinit() works under panic=abort builds.
#[test]
fn reinit_panic_abort() {
    let mut project = Project::new("reinit_panic_abort");
    project
        .file(
            "src/lib.rs",
            r#"
                use wasm_bindgen::prelude::*;

                static mut COUNTER: u32 = 0;

                #[wasm_bindgen]
                pub fn get_counter() -> u32 { unsafe { COUNTER } }

                #[wasm_bindgen]
                pub fn increment_counter() -> u32 {
                    unsafe { COUNTER += 1; COUNTER }
                }

                #[wasm_bindgen]
                pub fn simple_add(a: u32, b: u32) -> u32 { a + b }

                #[wasm_bindgen]
                pub fn signal_reinit() {
                    wasm_bindgen::handler::schedule_reinit();
                }
            "#,
        )
        .file(
            "Cargo.toml",
            &format!(
                "
                [package]
                name = \"reinit_panic_abort\"
                authors = []
                version = \"1.0.0\"
                edition = '2021'

                [dependencies]
                wasm-bindgen = {{ path = '{}' }}

                [lib]
                crate-type = ['cdylib']

                [workspace]
            ",
                REPO_ROOT.display(),
            ),
        );

    let out_dir = project.wasm_bindgen("--target nodejs").unwrap();

    fs::write(
        out_dir.join("test_reinit_abort.js"),
        r#"
const { describe, it } = require('node:test');
const assert = require('node:assert/strict');

let instanceCount = 0;
const OrigInstance = WebAssembly.Instance;
WebAssembly.Instance = function(module, imports) {
    instanceCount++;
    return new OrigInstance(module, imports);
};
const wasm = require('./reinit_panic_abort.js');
assert.strictEqual(instanceCount, 1, 'one instance on load');

describe('schedule_reinit under panic=abort', () => {
    it('signal_reinit then export call creates a new instance', () => {
        wasm.signal_reinit();
        assert.strictEqual(wasm.simple_add(1, 2), 3);
        assert.strictEqual(instanceCount, 2);
    });

    it('reinit resets statics', () => {
        wasm.increment_counter();
        wasm.increment_counter();
        assert.ok(wasm.get_counter() > 1);
        wasm.signal_reinit();
        wasm.simple_add(0, 0);
        assert.strictEqual(wasm.get_counter(), 0, 'counter reset to 0');
        assert.strictEqual(instanceCount, 3);
    });

    it('counter persists without reinit signal', () => {
        wasm.increment_counter();
        wasm.increment_counter();
        wasm.increment_counter();
        assert.strictEqual(wasm.get_counter(), 3);
        wasm.simple_add(0, 0);
        assert.strictEqual(wasm.get_counter(), 3);
    });

    it('multiple reinit cycles each produce a fresh instance', () => {
        const startInstances = instanceCount;
        for (let i = 0; i < 3; i++) {
            wasm.increment_counter();
            wasm.increment_counter();
            wasm.signal_reinit();
            wasm.simple_add(0, 0);
            assert.strictEqual(instanceCount, startInstances + i + 1);
            assert.strictEqual(wasm.get_counter(), 0);
        }
    });
});
"#,
    )
    .unwrap();

    Command::new("node")
        .arg("--test")
        .arg("test_reinit_abort.js")
        .current_dir(&out_dir)
        .assert()
        .success();
}

#[test]
fn multiple_start_functions() {
    let out_dir = Project::new("multiple_start_functions")
        .file(
            "src/lib.rs",
            r#"
                use wasm_bindgen::prelude::*;
                #[wasm_bindgen]
                extern "C" {
                    #[wasm_bindgen(js_namespace = console)]
                    fn log(data: &str);
                }

                #[wasm_bindgen(start)]
                fn start1() {
                    log("start1");
                }

                #[wasm_bindgen(start)]
                fn start2() {
                    log("start2");
                }
            "#,
        )
        .wasm_bindgen("--target nodejs")
        .unwrap();

    Command::new("node")
        .arg("-e")
        .arg("require('./multiple_start_functions.js')")
        .current_dir(out_dir)
        .assert()
        .success()
        .stdout(str::contains("start1"))
        .stdout(str::contains("start2"));
}

#[test]
fn private_start_function() {
    let out_dir = Project::new("private_start_function")
        .file(
            "src/lib.rs",
            r#"
                use wasm_bindgen::prelude::*;
                #[wasm_bindgen]
                extern "C" {
                    #[wasm_bindgen(js_namespace = console)]
                    fn log(data: &str);
                }

                #[wasm_bindgen(start, private)]
                fn my_start() {
                    log("started");
                }

                #[wasm_bindgen]
                pub fn greet() -> String {
                    "hello".to_string()
                }
            "#,
        )
        .wasm_bindgen("--target nodejs")
        .unwrap();

    // The start function should run but not be exported
    Command::new("node")
        .arg("-e")
        .arg(
            "const m = require('./private_start_function.js'); \
              console.log(typeof m.my_start); \
              console.log(m.greet());",
        )
        .current_dir(out_dir)
        .assert()
        .success()
        .stdout("started\nundefined\nhello\n");
}

#[test]
fn private_namespaced_classes_export_actual_ts_identifier() {
    let mut project = Project::new("private_namespaced_classes_export_actual_ts_identifier");
    let out_dir = project
        .file(
            "src/lib.rs",
            r#"
                use wasm_bindgen::prelude::*;

                #[wasm_bindgen(private, js_namespace = foo, js_name = "Point")]
                pub struct FooPoint {
                    pub x: i32,
                }

                #[wasm_bindgen(private, js_namespace = bar, js_name = "Point")]
                pub struct BarPoint {
                    pub y: i32,
                }

                #[wasm_bindgen(js_namespace = foo)]
                pub fn make_foo() -> FooPoint {
                    FooPoint { x: 1 }
                }

                #[wasm_bindgen(js_namespace = bar)]
                pub fn make_bar() -> BarPoint {
                    BarPoint { y: 2 }
                }
            "#,
        )
        .wasm_bindgen("")
        .unwrap();

    let d_ts = fs::read_to_string(
        out_dir.join("private_namespaced_classes_export_actual_ts_identifier.d.ts"),
    )
    .unwrap();

    assert!(d_ts.contains("export type { foo__Point };"));
    assert!(d_ts.contains("export type { bar__Point };"));
}

#[test]
fn emscripten_shared_memory_skips_thread_transform() {
    // In an emcc `--shared-memory` link the Emscripten runtime owns pthread
    // bootstrap and TLS, and the synthetic `__wasm_init_tls`/`__tls_size`
    // exports the thread transform consumes don't survive the link, so the
    // transform must be skipped rather than failing with
    // `failed to find __wasm_init_tls`.
    let root = TARGET_DIR
        .join("cli-tests")
        .join("emscripten_shared_memory_skips_thread_transform");
    drop(fs::remove_dir_all(&root));
    fs::create_dir_all(&root).unwrap();

    let mut module = walrus::Module::default();
    module.add_import_memory("env", "memory", true, false, 17, Some(16384), None);
    module.customs.add(RawCustomSection {
        name: "__wasm_bindgen_emscripten_marker".into(),
        data: vec![1],
    });
    let wasm_path = root.join("input.wasm");
    module.emit_wasm_file(&wasm_path).unwrap();

    let out_dir = root.join("pkg");
    fs::create_dir_all(&out_dir).unwrap();
    wasm_bindgen_cli::wasm_bindgen::run_cli_with_args([
        "wasm-bindgen".as_ref(),
        "--out-dir".as_ref(),
        out_dir.as_os_str(),
        wasm_path.as_os_str(),
    ])
    .unwrap();
}

#[test]
fn emscripten_reinit_is_noop_and_library_parses() {
    // Emscripten owns instantiation, so the reinit machinery that
    // `schedule_reinit()` turns on has nothing to reset there; it must not
    // be emitted. The closure
    // finalization registry (a multi-line `__postset`) must also come out as
    // a valid JS string literal.
    let mut project = Project::new("emscripten_reinit_is_noop_and_library_parses");
    project.file(
        "src/lib.rs",
        r#"
            use wasm_bindgen::prelude::*;

            #[wasm_bindgen]
            pub fn make_closure() -> JsValue {
                let cb = Closure::<dyn Fn()>::new(|| wasm_bindgen::handler::schedule_reinit());
                cb.into_js_value()
            }
        "#,
    );

    let built = project.build();
    let mut module = ModuleConfig::new().parse_file(&built).unwrap();
    module.customs.add(RawCustomSection {
        name: "__wasm_bindgen_emscripten_marker".into(),
        data: vec![1],
    });
    let emscripten_wasm = project.root.join("emscripten_input.wasm");
    module.emit_wasm_file(&emscripten_wasm).unwrap();

    let out_dir = project.root.join("pkg-emscripten");
    fs::create_dir_all(&out_dir).unwrap();
    wasm_bindgen_cli::wasm_bindgen::run_cli_with_args([
        "wasm-bindgen".as_ref(),
        "--out-dir".as_ref(),
        out_dir.as_os_str(),
        emscripten_wasm.as_os_str(),
    ])
    .unwrap();

    let lib = fs::read_to_string(out_dir.join("library_bindgen.js")).unwrap();
    assert!(
        !lib.contains("__wbg_reinit_scheduled") && !lib.contains("__wbg_reset_state"),
        "reinit machinery must not be emitted for emscripten:\n{lib}"
    );
    assert!(lib.contains("$CLOSURE_DTORS__postset"));

    // The library is a script evaluated by emcc's JS compiler, where
    // `addToLibrary` is provided.
    Command::new("node")
        .arg("-e")
        .arg("globalThis.addToLibrary = () => {}; require(process.argv[1])")
        .arg(out_dir.join("library_bindgen.js"))
        .assert()
        .success();
}

#[test]
fn heap_stack_pointer_args_not_shadowed() {
    // Without reference types a borrowed `JsValue` argument goes through the
    // `heap`/`stack_pointer` globals, which the emscripten library declares
    // itself rather than through an intrinsic.
    let mut project = Project::new("heap_stack_pointer_args_not_shadowed");
    project.file(
        "src/lib.rs",
        r#"
            use wasm_bindgen::prelude::*;

            #[wasm_bindgen]
            pub fn same(heap: &JsValue, stack_pointer: &JsValue) -> bool {
                heap == stack_pointer
            }
        "#,
    );
    project
        .cargo_cmd
        .env("RUSTUP_TOOLCHAIN", "nightly")
        .env("RUSTFLAGS", "-C target-cpu=mvp")
        .arg("-Zbuild-std=std,panic_abort");

    let built = project.build();
    let mut module = ModuleConfig::new().parse_file(&built).unwrap();
    module.customs.add(RawCustomSection {
        name: "__wasm_bindgen_emscripten_marker".into(),
        data: vec![1],
    });
    let emscripten_wasm = project.root.join("emscripten_input.wasm");
    module.emit_wasm_file(&emscripten_wasm).unwrap();

    let out_dir = project.root.join("pkg-emscripten");
    fs::create_dir_all(&out_dir).unwrap();
    wasm_bindgen_cli::wasm_bindgen::run_cli_with_args([
        "wasm-bindgen".as_ref(),
        "--out-dir".as_ref(),
        out_dir.as_os_str(),
        emscripten_wasm.as_os_str(),
    ])
    .unwrap();
    let lib = fs::read_to_string(out_dir.join("library_bindgen.js")).unwrap();
    assert!(lib.contains("(heap2, stack_pointer2)"), "{lib}");
    assert!(lib.contains("heap[stack_pointer++] = undefined;"), "{lib}");

    let js = run_wasm_bindgen(&built, &project.root.join("pkg"), "--target bundler").unwrap();
    let js = fs::read_to_string(js.join("heap_stack_pointer_args_not_shadowed_bg.js")).unwrap();
    assert!(js.contains("function same(heap2, stack_pointer2)"), "{js}");
    assert!(js.contains("heap[stack_pointer++] = undefined;"), "{js}");
}

#[test]
fn emscripten_namespaced_exports_valid_ts() {
    // Covers all three TS-emission bugs for namespaced (`js_namespace`)
    // exports in emscripten output:
    //   * mangled identifier (`app__math__Calc`) leaking as a public type,
    //   * spurious unqualified `Calc:` property on BindgenModule,
    //   * `export let app: { ... }` ending up inside the interface body
    //     (TS1131 — invalid syntax).
    //
    // Includes the original repro shape (deep `["app", "math"]`
    // namespace with a struct + impl carrying a constructor and a
    // method), plus same-`js_name` collisions across namespaces (which
    // require the mangled identifier as the disambiguator inside the
    // namespace shape), plus a namespaced enum and free function (same
    // emission path).
    let mut project = Project::new("emscripten_namespaced_exports_valid_ts");
    project.file(
        "src/lib.rs",
        r#"
            use wasm_bindgen::prelude::*;

            // Original repro: deep namespace, struct + impl, constructor + method.
            #[wasm_bindgen(js_namespace = ["app", "math"])]
            pub struct Calc {
                value: i32,
            }

            #[wasm_bindgen(js_namespace = ["app", "math"])]
            impl Calc {
                #[wasm_bindgen(constructor)]
                pub fn new(initial: i32) -> Calc {
                    Calc { value: initial }
                }
                pub fn double(&self) -> i32 {
                    self.value * 2
                }
            }

            // Same-`js_name` across namespaces must not collide.
            #[wasm_bindgen(js_namespace = foo, js_name = "Point")]
            pub struct FooPoint {
                pub x: i32,
            }

            #[wasm_bindgen(js_namespace = bar, js_name = "Point")]
            pub struct BarPoint {
                pub y: i32,
            }

            // Namespaced enum + free function share the namespaced-export
            // emission path; cover them in the same fixture.
            #[wasm_bindgen(js_namespace = ["app", "math"])]
            pub enum Op {
                Add = 0,
                Sub = 1,
            }

            #[wasm_bindgen(js_namespace = ["app", "math"])]
            pub fn pi() -> f64 {
                3.14
            }
        "#,
    );

    let built = project.build();
    let mut module = ModuleConfig::new().parse_file(&built).unwrap();
    module.customs.add(RawCustomSection {
        name: "__wasm_bindgen_emscripten_marker".into(),
        data: vec![1],
    });

    let emscripten_wasm = project.root.join("emscripten_input.wasm");
    module.emit_wasm_file(&emscripten_wasm).unwrap();

    let out_dir = project.root.join("pkg-emscripten");
    fs::create_dir_all(&out_dir).unwrap();
    wasm_bindgen_cli::wasm_bindgen::run_cli_with_args([
        "wasm-bindgen".as_ref(),
        "--out-dir".as_ref(),
        out_dir.as_os_str(),
        emscripten_wasm.as_os_str(),
    ])
    .unwrap();

    // Only the public namespace roots carry the `__export`/`__force`
    // attributes; the hoisted leaves stay private, reachable through the
    // root's `__deps`.
    let lib = fs::read_to_string(out_dir.join("library_bindgen.js")).unwrap();
    for root in ["app", "foo", "bar"] {
        assert!(
            lib.contains(&format!("${root}__export: true"))
                && lib.contains(&format!("${root}__force: true")),
            "namespace root {root} should carry __export/__force:\n{lib}"
        );
    }
    for leaf in [
        "app__math__Calc",
        "app__math__Op",
        "app__math__pi",
        "foo__Point",
        "bar__Point",
    ] {
        assert!(
            !lib.contains(&format!("${leaf}__export")) && !lib.contains(&format!("${leaf}__force")),
            "namespace leaf {leaf} must not carry __export/__force:\n{lib}"
        );
        assert!(
            lib.contains(&format!("'${leaf}'")),
            "namespace leaf {leaf} must be reachable via __deps:\n{lib}"
        );
    }

    let d_ts_path = out_dir.join("emscripten_input.d.ts");
    let d_ts = fs::read_to_string(&d_ts_path).unwrap();

    // --- Bug 1: mangled identifier must stay module-internal. ---
    // `declare class` keeps the type reachable inside the .d.ts (so the
    // namespace shape can write `typeof app__math__Calc`) without
    // exporting the mangled name to consumers.
    for mangled in [
        "app__math__Calc",
        "foo__Point",
        "bar__Point",
        "app__math__Op",
    ] {
        let declare_class = format!("declare class {mangled}");
        let declare_enum = format!("declare enum {mangled}");
        assert!(
            d_ts.contains(&declare_class) || d_ts.contains(&declare_enum),
            "expected `declare class|enum {mangled}` in .d.ts, got:\n{d_ts}"
        );
        let export_class = format!("export class {mangled}");
        let export_enum = format!("export enum {mangled}");
        assert!(
            !d_ts.contains(&export_class),
            "mangled identifier `{mangled}` must not be `export`-ed"
        );
        assert!(
            !d_ts.contains(&export_enum),
            "mangled identifier `{mangled}` must not be `export`-ed"
        );
    }

    // --- Bug 2a: no direct unqualified entries on BindgenModule for
    // namespaced items. They are only reachable via the namespace.
    // Check the *top-level* of the interface body (4-space indent only)
    // — nested occurrences inside `app: { math: { ... } }` are fine
    // and required. ---
    let interface_body = d_ts
        .split_once("interface BindgenModule {")
        .and_then(|(_, rest)| rest.split_once("\n}"))
        .map(|(body, _)| body)
        .expect("BindgenModule interface body");
    let top_level: String = interface_body
        .lines()
        .filter(|line| {
            // Top-level entries inside the interface are indented by
            // exactly 4 spaces (the `for line in self.typescript.lines()`
            // splicer adds 2 spaces, on top of any indent the line
            // already carried). Nested-namespace entries indent deeper.
            line.starts_with("    ") && !line.starts_with("        ")
        })
        .collect::<Vec<_>>()
        .join("\n");
    for forbidden in [
        "Calc: typeof",
        "Point: typeof",
        "Op: typeof",
        "pi: typeof",
        "pi(): number",
    ] {
        assert!(
            !top_level.contains(forbidden),
            "BindgenModule top-level must not carry `{forbidden}`; \
             namespaced items belong inside the namespace shape.\n\
             top-level lines:\n{top_level}\n\nfull body:\n{interface_body}"
        );
    }

    // --- Bug 2b: namespace shape must be an interface member, not an
    // `export let` statement (TS1131: Property or signature expected). ---
    assert!(
        !interface_body.contains("export let"),
        "`export let` inside an interface body is invalid TS:\n{interface_body}"
    );
    assert!(
        !interface_body.contains(" let "),
        "`let` declarations are invalid inside an interface body:\n{interface_body}"
    );
    // The top-level namespaces must appear as interface members.
    assert!(interface_body.contains("app: {"));
    assert!(interface_body.contains("foo: {"));
    assert!(interface_body.contains("bar: {"));

    // The nested namespace shape must preserve depth: `app: { math: { Calc, Op, pi } }`.
    // Use the mangled identifier in the `typeof` reference (the
    // disambiguator that survives namespace collisions).
    assert!(
        d_ts.contains("Calc: typeof app__math__Calc"),
        ".d.ts is missing nested `Calc: typeof app__math__Calc`:\n{d_ts}"
    );
    assert!(
        d_ts.contains("Op: typeof app__math__Op"),
        ".d.ts is missing nested `Op: typeof app__math__Op`:\n{d_ts}"
    );
    assert!(
        d_ts.contains("pi: typeof app__math__pi"),
        ".d.ts is missing nested `pi: typeof app__math__pi`:\n{d_ts}"
    );

    // The constructor + method on the namespaced class must reach the
    // mangled `declare class` body unchanged.
    assert!(
        d_ts.contains("constructor(initial: number)"),
        ".d.ts is missing constructor signature:\n{d_ts}"
    );
    assert!(
        d_ts.contains("double(): number"),
        ".d.ts is missing method signature:\n{d_ts}"
    );

    // Same-`js_name` classes in different namespaces must coexist via
    // their mangled identifiers under each namespace shape.
    assert!(d_ts.contains("Point: typeof foo__Point"));
    assert!(d_ts.contains("Point: typeof bar__Point"));
    assert!(!d_ts.contains("Point: typeof Point"));

    // --- End-to-end TS validity: parse the .d.ts with `tsc --noEmit
    // --strict`. Substring assertions can't catch every shape of
    // TS-invalid emission; this is the canonical check. CI installs
    // `typescript` globally before `cargo test` runs; locally the test
    // skips gracefully when tsc isn't on PATH. ---
    if let Some(tsc) = which("tsc") {
        let status = std::process::Command::new(tsc)
            .args([
                "--noEmit",
                "--strict",
                "--skipLibCheck",
                "--lib",
                "esnext,dom",
            ])
            .arg(&d_ts_path)
            .status()
            .expect("failed to invoke tsc");
        assert!(
            status.success(),
            "`tsc --noEmit --strict` rejected the generated .d.ts at {}",
            d_ts_path.display()
        );
    } else {
        eprintln!(
            "skipping tsc validation of {} (tsc not on PATH)",
            d_ts_path.display()
        );
    }
}

#[test]
fn emscripten_exports_hoisted_to_library_symbols() {
    // Clean exports are hoisted into top-level `addToLibrary` symbols carrying
    // `__export`/`__force` attributes so emscripten emits them itself.
    let mut project = Project::new("emscripten_exports_hoisted_to_library_symbols");
    project.file(
        "src/lib.rs",
        r#"
            use wasm_bindgen::prelude::*;

            #[wasm_bindgen]
            pub fn add(a: i32, b: i32) -> i32 {
                a + b
            }

            #[wasm_bindgen]
            pub enum Color {
                Red = 0,
                Green = 1,
            }

            // A private class must stay module-internal: hoisted, but not
            // attached to Module nor self-registered as a public export.
            #[wasm_bindgen(private)]
            pub struct Secret {
                value: i32,
            }

            #[wasm_bindgen]
            impl Secret {
                #[wasm_bindgen(constructor)]
                pub fn new() -> Secret {
                    Secret { value: 0 }
                }
            }

            #[wasm_bindgen]
            pub struct Counter {
                value: i32,
            }

            #[wasm_bindgen]
            impl Counter {
                #[wasm_bindgen(constructor)]
                pub fn new(start: i32) -> Counter {
                    Counter { value: start }
                }
                pub fn inc(&mut self) -> i32 {
                    self.value += 1;
                    self.value
                }
            }
        "#,
    );

    let built = project.build();
    let mut module = ModuleConfig::new().parse_file(&built).unwrap();
    module.customs.add(RawCustomSection {
        name: "__wasm_bindgen_emscripten_marker".into(),
        data: vec![1],
    });
    let emscripten_wasm = project.root.join("emscripten_input.wasm");
    module.emit_wasm_file(&emscripten_wasm).unwrap();

    let out_dir = project.root.join("pkg-emscripten");
    fs::create_dir_all(&out_dir).unwrap();
    wasm_bindgen_cli::wasm_bindgen::run_cli_with_args([
        "wasm-bindgen".as_ref(),
        "--out-dir".as_ref(),
        out_dir.as_os_str(),
        emscripten_wasm.as_os_str(),
    ])
    .unwrap();

    let lib = fs::read_to_string(out_dir.join("library_bindgen.js")).unwrap();

    // Free function hoisted to its own library symbol with Module attachment.
    assert!(
        lib.contains("$add: function add("),
        "add should be a hoisted library function:\n{lib}"
    );
    assert!(
        lib.contains("$add__postset: \"Module['add'] = add;\""),
        "add should attach to Module via __postset:\n{lib}"
    );
    // Class + its finalization registry hoisted to library symbols. Classes
    // are `=`-prefixed string snippets so jsifier emits `var Counter = class
    // Counter {...}` rather than an `export class` declaration (which crashes
    // emcc's acorn-optimizer).
    assert!(
        lib.contains(r#"$Counter: "=class Counter"#),
        "Counter should be a hoisted string-snippet library class:\n{lib}"
    );
    assert!(
        lib.contains("$CounterFinalization:"),
        "Counter's finalization registry should be a sibling library symbol:\n{lib}"
    );
    assert!(
        lib.contains("$Counter__deps: ['$initBindgen', '$CounterFinalization']"),
        "Counter should depend on $initBindgen + its finalizer:\n{lib}"
    );
    // Enum hoisted as a string-valued symbol so the freeze is emitted verbatim.
    assert!(
        lib.contains(r#"$Color: "Object.freeze("#),
        "Color enum should be a hoisted string-valued library symbol:\n{lib}"
    );
    // Finalization registry built in a __postset to avoid re-serialization.
    assert!(
        lib.contains("$CounterFinalization: undefined,")
            && lib.contains(
                r#"$CounterFinalization__postset: "CounterFinalization = (typeof FinalizationRegistry"#
            ),
        "CounterFinalization should be constructed in a __postset:\n{lib}"
    );
    // Public exports carry the `__export`/`__force` symbol attributes so
    // emscripten includes and exports them itself.
    for name in ["add", "Counter", "Color"] {
        assert!(
            lib.contains(&format!("${name}__export: true")),
            "{name} should carry __export: true:\n{lib}"
        );
        assert!(
            lib.contains(&format!("${name}__force: true")),
            "{name} should carry __force: true:\n{lib}"
        );
    }
    // No EXPORTED_FUNCTIONS mutation and no extraLibraryFuncs force-keep:
    // the symbol attributes replace both mechanisms.
    assert!(
        !lib.contains("EXPORTED_FUNCTIONS"),
        "generated library must not mutate EXPORTED_FUNCTIONS:\n{lib}"
    );
    assert!(
        !lib.contains("extraLibraryFuncs"),
        "generated library must not push to extraLibraryFuncs:\n{lib}"
    );
    // The init closure roots the graph via __force instead.
    assert!(
        lib.contains("$initBindgen__force: true"),
        "$initBindgen must be force-included:\n{lib}"
    );
    assert!(
        lib.contains("$Counter__deps: ['$initBindgen', '$CounterFinalization']"),
        "Counter must keep its finalization registry via __deps:\n{lib}"
    );
    // A private class is hoisted but must NOT be exposed as a public export.
    assert!(
        lib.contains(r#"$Secret: "=class Secret"#),
        "private class should still be hoisted as a library symbol:\n{lib}"
    );
    assert!(
        !lib.contains("$Secret__export") && !lib.contains("$Secret__force"),
        "private class must not carry __export/__force attributes:\n{lib}"
    );
    assert!(
        !lib.contains("Module['Secret']"),
        "private class must not attach to Module:\n{lib}"
    );
    // They must no longer be inlined inside the $initBindgen closure.
    let init = lib
        .split_once("$initBindgen: () =>")
        .map(|(_, rest)| rest)
        .expect("$initBindgen present");
    let init_body = init
        .split_once("\n            });")
        .map(|(b, _)| b)
        .unwrap_or(init);
    assert!(
        !init_body.contains("class Counter") && !init_body.contains("function add("),
        "exports must not be inlined in $initBindgen:\n{init_body}"
    );
}

#[test]
fn emscripten_private_class_references_are_deps() {
    // A private class carries no `__force`, so emcc keeps it only if a kept
    // symbol lists it in `__deps`. Every adapter that names the class
    // (`__wrap`, `__unwrap`, `_assertClass`) must record that edge, or a
    // private class that is only created from Rust is dropped and the
    // reference throws a `ReferenceError` at runtime. Each case is its own
    // crate so that it is the only reference to the class.
    const CLASSES: &str = r#"
        use wasm_bindgen::prelude::*;

        #[wasm_bindgen(private)]
        pub struct Secret {
            value: u32,
        }

        #[wasm_bindgen]
        impl Secret {
            pub fn value(&self) -> u32 {
                self.value
            }
        }

        // Only referenced from its own class body.
        #[wasm_bindgen(private)]
        pub struct Unused {
            value: u32,
        }

        #[wasm_bindgen]
        impl Unused {
            #[wasm_bindgen(constructor)]
            pub fn new() -> Unused {
                Unused { value: 0 }
            }
        }
    "#;
    let cases = [
        // `JsValue::from(Secret)` goes through an import shim that calls
        // `Secret.__wrap`.
        (
            "import_wrap",
            "#[wasm_bindgen]
             pub fn secret_as_value(value: u32) -> JsValue {
                 Secret { value }.into()
             }",
        ),
        // `Vec<Secret>` from JS goes through an import shim that calls
        // `Secret.__unwrap`.
        (
            "import_unwrap",
            "#[wasm_bindgen]
             pub fn sum_secrets(secrets: Vec<Secret>) -> u32 {
                 secrets.iter().map(|s| s.value).sum()
             }",
        ),
        // An export returning the class calls `Secret.__wrap`.
        (
            "export_wrap",
            "#[wasm_bindgen]
             pub fn make_secret(value: u32) -> Secret {
                 Secret { value }
             }",
        ),
        // An export taking the class calls `_assertClass(secret, Secret)`.
        (
            "export_assert_class",
            "#[wasm_bindgen]
             pub fn read_secret(secret: &Secret) -> u32 {
                 secret.value
             }",
        ),
    ];

    for (case, src) in cases {
        let name = format!("emscripten_private_class_references_are_deps_{case}");
        let mut project = Project::new(name.as_str());
        project.file("src/lib.rs", &format!("{CLASSES}\n{src}\n"));

        let built = project.build();
        let mut module = ModuleConfig::new().parse_file(&built).unwrap();
        module.customs.add(RawCustomSection {
            name: "__wasm_bindgen_emscripten_marker".into(),
            data: vec![1],
        });
        let emscripten_wasm = project.root.join("emscripten_input.wasm");
        module.emit_wasm_file(&emscripten_wasm).unwrap();

        let out_dir = project.root.join("pkg-emscripten");
        fs::create_dir_all(&out_dir).unwrap();
        wasm_bindgen_cli::wasm_bindgen::run_cli_with_args([
            "wasm-bindgen".as_ref(),
            "--out-dir".as_ref(),
            out_dir.as_os_str(),
            emscripten_wasm.as_os_str(),
        ])
        .unwrap();

        let lib = fs::read_to_string(out_dir.join("library_bindgen.js")).unwrap();

        // Both classes stay private.
        for class in ["Secret", "Unused"] {
            assert!(
                lib.contains(&format!(r#"${class}: "=class {class}"#)),
                "{case}: {class} should be a hoisted library class:\n{lib}"
            );
            assert!(
                !lib.contains(&format!("${class}__export"))
                    && !lib.contains(&format!("${class}__force")),
                "{case}: {class} must not carry __export/__force:\n{lib}"
            );
        }

        // An import shim is its own library symbol and must list the class
        // in its `__deps`.
        let call = match case {
            "import_wrap" => Some("Secret.__wrap("),
            "import_unwrap" => Some("Secret.__unwrap("),
            _ => None,
        };
        if let Some(call) = call {
            let shim = lib
                .split("addToLibrary({")
                .find(|b| b.trim_start().starts_with("__wbg_") && b.contains(call))
                .unwrap_or_else(|| panic!("{case}: no import shim calls `{call}`:\n{lib}"));
            assert!(
                shim.lines()
                    .any(|l| l.contains("__deps: [") && l.contains("'$Secret'")),
                "{case}: import shim calling `{call}` must depend on $Secret:\n{shim}"
            );
        }

        // `$initBindgen` is forced and lists every symbol an adapter
        // references, which is what keeps the class in export bodies alive.
        let init_deps = lib
            .lines()
            .find(|l| l.contains("$initBindgen__deps: ["))
            .expect("$initBindgen__deps present");
        assert!(
            init_deps.contains("'$Secret'"),
            "{case}: $initBindgen must depend on $Secret:\n{init_deps}"
        );

        // A private class referenced only from its own body stays droppable.
        assert!(
            !lib.lines()
                .any(|l| l.contains("__deps: [") && l.contains("'$Unused'")),
            "{case}: nothing may depend on Unused:\n{lib}"
        );
    }
}

#[test]
fn emscripten_jspi_codegen() {
    // On the emscripten target under `--cfg wasm_bindgen_unstable_jspi` (the
    // runtime then emits the `__wasm_bindgen_emscripten_jspi_marker` section)
    // the fibers belong to emscripten's JSPI runtime (`-sJSPI_HOOKS` /
    // `-sREENTRANT_JSPI`): wasm-bindgen emits no shadow-stack instrumentation
    // of its own and instead wraps the jspi exports and suspending imports
    // with the `__jspi_*` lifecycle hook exports that runtime provides.
    // Without the marker it keeps its own shadow-stack instrumentation, as on
    // every other target. The JS glue is the same `WebAssembly.promising` /
    // `WebAssembly.Suspending` as on other targets, in JS library form:
    // exports hoist as `async function` symbols, the promising cache is a
    // library symbol, and the suspending import is rewrapped via `__postset`
    // (a Suspending instance can't be stringified through the compile-time
    // jsifier).
    let mut project = Project::new("emscripten_jspi_codegen");
    project.file(
        "src/lib.rs",
        r#"
            use wasm_bindgen::prelude::*;

            #[wasm_bindgen]
            extern "C" {
                #[wasm_bindgen(suspending)]
                fn sleep(ms: u32);
            }

            #[wasm_bindgen(jspi)]
            pub fn do_work() {
                sleep(100);
            }

            #[wasm_bindgen(jspi)]
            pub fn compute() -> u32 {
                sleep(1);
                42
            }
        "#,
    );

    let built = project.build();
    // `emit_wasm` consumes the custom sections, so parse afresh per emit.
    let emscripten_module = |jspi_marker: bool| {
        let mut module = ModuleConfig::new().parse_file(&built).unwrap();
        module.customs.add(RawCustomSection {
            name: "__wasm_bindgen_emscripten_marker".into(),
            data: vec![1],
        });
        if jspi_marker {
            module.customs.add(RawCustomSection {
                name: "__wasm_bindgen_emscripten_jspi_marker".into(),
                data: vec![1],
            });
        }
        module
    };

    // Without the cfg marker, the shadow-stack instrumentation runs against
    // emscripten's `__stack_pointer` as it does elsewhere.
    let stack_wasm = project.root.join("emscripten_stack.wasm");
    emscripten_module(false)
        .emit_wasm_file(&stack_wasm)
        .unwrap();
    let stack_dir = project.root.join("pkg-emscripten-stack");
    fs::create_dir_all(&stack_dir).unwrap();
    wasm_bindgen_cli::wasm_bindgen::run_cli_with_args([
        "wasm-bindgen".as_ref(),
        "--out-dir".as_ref(),
        stack_dir.as_os_str(),
        stack_wasm.as_os_str(),
    ])
    .unwrap();
    let stack_module = ModuleConfig::new()
        .parse_file(stack_dir.join("emscripten_stack_bg.wasm"))
        .unwrap();
    assert!(
        stack_module
            .globals
            .iter()
            .any(|g| g.name.as_deref() == Some("__jspi_stack_base")),
        "without the marker the output should carry the __jspi_stack_base global"
    );

    // With the marker but without emscripten's hook runtime linked in, JSPI
    // is refused with a pointer at the link flag.
    let no_hooks_wasm = project.root.join("emscripten_no_hooks.wasm");
    emscripten_module(true)
        .emit_wasm_file(&no_hooks_wasm)
        .unwrap();
    let no_hooks_dir = project.root.join("pkg-emscripten-no-hooks");
    fs::create_dir_all(&no_hooks_dir).unwrap();
    let err = wasm_bindgen_cli::wasm_bindgen::run_cli_with_args([
        "wasm-bindgen".as_ref(),
        "--out-dir".as_ref(),
        no_hooks_dir.as_os_str(),
        no_hooks_wasm.as_os_str(),
    ])
    .unwrap_err();
    assert!(
        format!("{err:?}").contains("-sJSPI_HOOKS"),
        "missing hooks should be reported:\n{err:?}"
    );

    // Stand in for libjspi: the four hook exports emscripten's
    // `REQUIRED_EXPORTS` puts in the linked module.
    let mut module = emscripten_module(true);
    let before = module.types.add(&[], &[walrus::ValType::I64]);
    let after = module
        .types
        .add(&[walrus::ValType::I64, walrus::ValType::I32], &[]);
    for (name, ty) in [
        ("__jspi_enter", before),
        ("__jspi_exit", after),
        ("__jspi_suspend", before),
        ("__jspi_resume", after),
    ] {
        let (params, results) = {
            let ty = module.types.get(ty);
            (ty.params().to_vec(), ty.results().to_vec())
        };
        let mut builder = walrus::FunctionBuilder::new(&mut module.types, &params, &results);
        let locals: Vec<_> = params.iter().map(|p| module.locals.add(*p)).collect();
        if !results.is_empty() {
            builder.func_body().i64_const(0);
        }
        let func = builder.finish(locals, &mut module.funcs);
        module.funcs.get_mut(func).name = Some(name.to_string());
        module.exports.add(name, func);
    }
    let emscripten_wasm = project.root.join("emscripten_input.wasm");
    module.emit_wasm_file(&emscripten_wasm).unwrap();

    let out_dir = project.root.join("pkg-emscripten");
    fs::create_dir_all(&out_dir).unwrap();
    wasm_bindgen_cli::wasm_bindgen::run_cli_with_args([
        "wasm-bindgen".as_ref(),
        "--out-dir".as_ref(),
        out_dir.as_os_str(),
        emscripten_wasm.as_os_str(),
    ])
    .unwrap();

    let lib = fs::read_to_string(out_dir.join("library_bindgen.js")).unwrap();

    // JSPI exports hoist as async library functions awaiting the promising
    // call, with a lazily-initialized promising cache as a library symbol.
    assert!(
        lib.contains("$do_work: async function do_work("),
        "do_work should hoist as an async library function:\n{lib}"
    );
    assert!(
        lib.contains("$compute: async function compute("),
        "compute should hoist as an async library function:\n{lib}"
    );
    // The promising target is the raw export: the mangled `_do_work` binding
    // may be an assertion wrapper under emcc's `-sASSERTIONS`.
    assert!(
        lib.contains("WebAssembly.promising(wasmExports[\"do_work\"])"),
        "do_work should call through WebAssembly.promising:\n{lib}"
    );
    assert!(
        lib.contains("$__wbg_jspi_do_work: \"undefined\""),
        "the promising cache should be a library symbol:\n{lib}"
    );

    // The suspending import stays a plain library function and is rewrapped
    // with `WebAssembly.Suspending` via its `__postset`.
    let suspend_postset = lib
        .lines()
        .find(|l| l.contains("__postset") && l.contains("WebAssembly.Suspending"))
        .unwrap_or_else(|| panic!("missing Suspending __postset:\n{lib}"));
    assert!(
        suspend_postset.contains("__wbg_sleep_"),
        "the Suspending postset should target the sleep import:\n{lib}"
    );

    // The wasm carries the hook wrappers and none of the shadow-stack
    // machinery of the non-emscripten transform.
    let out_module = ModuleConfig::new()
        .parse_file(out_dir.join("emscripten_input_bg.wasm"))
        .unwrap();
    assert!(
        !out_module
            .globals
            .iter()
            .any(|g| g.name.as_deref() == Some("__jspi_stack_base")),
        "emscripten output must not carry wasm-bindgen's fiber stack globals"
    );
    let calls_hook = |export: &str, hook: &str| {
        let walrus::ExportItem::Function(f) = out_module
            .exports
            .iter()
            .find(|e| e.name == export)
            .unwrap()
            .item
        else {
            panic!("`{export}` is not a function export")
        };
        let hook = out_module.funcs.by_name(hook).unwrap();
        let walrus::FunctionKind::Local(local) = &out_module.funcs.get(f).kind else {
            panic!("`{export}` should be a local function")
        };
        struct Scan(walrus::FunctionId, bool);
        impl<'a> walrus::ir::Visitor<'a> for Scan {
            fn visit_call(&mut self, call: &walrus::ir::Call) {
                self.1 |= call.func == self.0;
            }
        }
        let mut scan = Scan(hook, false);
        walrus::ir::dfs_in_order(&mut scan, local, local.entry_block());
        scan.1
    };
    assert!(
        calls_hook("do_work", "__jspi_enter") && calls_hook("do_work", "__jspi_exit"),
        "do_work export should be wrapped with the enter/exit hooks"
    );
    assert!(
        calls_hook("compute", "__jspi_enter"),
        "compute export should be wrapped with the enter hook"
    );
}

/// Whether an `emcc` recent enough for the `-sWASM_BINDGEN` post-link flow
/// (>= 6.0.10) is on `PATH`. Prints a skip notice and returns `false` when
/// there's no `emcc` at all; panics on one that's too old.
fn require_emcc(test: &str) -> bool {
    let Some(emcc) = which("emcc") else {
        eprintln!("skipping {test}: `emcc` not found on PATH");
        return false;
    };
    let version = Command::new(&emcc).arg("--version").output().unwrap();
    let version = String::from_utf8_lossy(&version.stdout);
    let (major, minor, patch) = version
        .lines()
        .next()
        .and_then(|l| {
            l.split_whitespace().find_map(|w| {
                // `6.0.10` from a release, `6.0.10-git` from a checkout.
                let w = w.split('-').next().unwrap();
                let mut it = w.split('.').map(|n| n.parse::<u32>().ok());
                Some((it.next()??, it.next()??, it.next()??))
            })
        })
        .unwrap_or_else(|| panic!("could not parse emcc version from {version:?}"));
    assert!(
        (major, minor, patch) >= (6, 0, 10),
        "{test} needs emcc >= 6.0.10 for the -sWASM_BINDGEN post-link flow, found \
         {major}.{minor}.{patch}"
    );
    true
}

/// `PATH` with this workspace's `wasm-bindgen` CLI first, for emcc's
/// `-sWASM_BINDGEN` post-link step to resolve.
fn path_with_workspace_cli() -> std::ffi::OsString {
    let cli_dir = Path::new(env!("CARGO_BIN_EXE_wasm-bindgen"))
        .parent()
        .unwrap();
    env::join_paths(
        std::iter::once(cli_dir.to_path_buf())
            .chain(env::split_paths(&env::var_os("PATH").unwrap_or_default())),
    )
    .unwrap()
}

/// End-to-end emscripten build as a user would do it: a bin crate built with
/// `cargo build --target wasm32-unknown-emscripten` and `-sWASM_BINDGEN`, so
/// emcc links via wasm-ld, runs this workspace's `wasm-bindgen` CLI from
/// `PATH` as a post-link step and integrates the bindings into its output,
/// which node then exercises. Needs emcc >= 6.0.10 on `PATH`; skipped
/// otherwise (CI runs it in the emscripten job).
///
/// The `experimental_tokio` export is the runtime coverage for the tokio
/// attribute: the harness in `tests/wasm32-emscripten` only checks the
/// generated library.
#[test]
fn emscripten_end_to_end() {
    if !require_emcc("emscripten_end_to_end") {
        return;
    }

    let mut project = Project::new("emscripten_end_to_end");
    project.target("wasm32-unknown-emscripten");
    project
        .file(
            "Cargo.toml",
            &format!(
                r#"
                [package]
                name = "emscripten_end_to_end"
                version = "0.0.0"
                edition = "2021"

                [dependencies]
                wasm-bindgen = {{ path = "{root}" }}
                wasm-bindgen-futures = {{ path = "{root}/crates/futures" }}
                js-sys = {{ path = "{root}/crates/js-sys" }}
                tokio = {{ version = "1.55", default-features = false, features = ["rt", "time"] }}

                [workspace]
                "#,
                root = REPO_ROOT.display(),
            ),
        )
        // The documented configuration, plus `-sERROR_ON_UNDEFINED_SYMBOLS=0`
        // for tokio's epoll listener intrinsics on the Emscripten 6.0.10 the
        // JSPI patchset is based on.
        .file(
            ".cargo/config.toml",
            r#"
            [target.wasm32-unknown-emscripten]
            rustflags = [
              "-Cpanic=abort",
              "-Cllvm-args=-enable-emscripten-cxx-exceptions=0",
              "-Crelocation-model=static",
              "--cfg=wasm_bindgen_unstable_tokio",
              "--cfg=tokio_unstable",
              "-Clink-arg=-sWASM_BINDGEN",
              "-Clink-arg=-Wno-experimental",
              "-Clink-arg=-sERROR_ON_UNDEFINED_SYMBOLS=0",
              "-Clink-arg=-sMODULARIZE",
              "-Clink-arg=-sEXPORT_ES6",
            ]
            "#,
        )
        .file(
            "src/main.rs",
            r#"
            use wasm_bindgen::prelude::*;

            #[wasm_bindgen]
            pub fn add(a: u32, b: u32) -> u32 {
                a + b
            }

            #[wasm_bindgen]
            pub fn greet(name: &str) -> String {
                format!("Hello, {name}!")
            }

            #[wasm_bindgen]
            pub struct Counter {
                n: u32,
            }

            #[wasm_bindgen]
            impl Counter {
                #[wasm_bindgen(constructor)]
                pub fn new(n: u32) -> Counter {
                    Counter { n }
                }

                pub fn incr(&mut self) -> u32 {
                    self.n += 1;
                    self.n
                }
            }

            #[wasm_bindgen]
            pub async fn delayed(v: u32) -> u32 {
                let p = js_sys::Promise::resolve(&JsValue::from(v));
                let r = wasm_bindgen_futures::JsFuture::from(p).await.unwrap();
                r.as_f64().unwrap() as u32 + 1
            }

            #[wasm_bindgen]
            extern "C" {
                #[wasm_bindgen(js_name = "rustAbortHook")]
                fn rust_abort_hook();
            }

            #[wasm_bindgen]
            pub fn install_abort_hook() {
                wasm_bindgen::handler::set_on_abort(|| rust_abort_hook());
            }

            #[wasm_bindgen]
            pub fn panic_now() {
                panic!("abort strategy");
            }

            #[wasm_bindgen]
            pub fn now_secs() -> f64 {
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs_f64()
            }

            // Private and only ever created from Rust, so only `__deps`
            // edges keep it in emcc's output (the wasm-streams
            // `IntoUnderlyingSource` pattern).
            #[wasm_bindgen(private)]
            pub struct Token {
                n: u32,
            }

            #[wasm_bindgen]
            impl Token {
                pub fn get(&self) -> u32 {
                    self.n
                }
            }

            #[wasm_bindgen]
            pub fn call_with_token(f: &js_sys::Function, n: u32) -> JsValue {
                f.call1(&JsValue::NULL, &Token { n }.into()).unwrap()
            }

            #[wasm_bindgen(experimental_tokio)]
            pub async fn tokio_sleep_spawn(ms: u32) -> u32 {
                tokio::time::sleep(std::time::Duration::from_millis(ms as u64)).await;
                tokio::spawn(async move { ms + 1 }).await.unwrap()
            }

            // Woken from host context while its loop is idle: only the
            // promise settling can get the loop ticked.
            #[wasm_bindgen(experimental_tokio)]
            pub async fn tokio_host_wake(p: js_sys::Promise) -> u32 {
                let v = wasm_bindgen_futures::JsFuture::from(p).await.unwrap();
                v.as_f64().unwrap() as u32 + 1
            }

            // More ready tasks than one tick runs, next to a sibling that
            // never stops yielding: the loop returns to the host between
            // batches, so `host_turned` reports the host's own timer fired.
            #[wasm_bindgen(experimental_tokio)]
            pub async fn tokio_batches(host_turned: js_sys::Function) -> u32 {
                let tasks: Vec<_> = (0..200).map(|i| tokio::spawn(async move { i })).collect();
                let greedy = tokio::spawn(async {
                    loop {
                        tokio::task::yield_now().await;
                    }
                });
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
                greedy.abort();
                if !host_turned.call0(&JsValue::NULL).unwrap().is_truthy() {
                    return 0;
                }
                let mut sum = 0;
                for task in tasks {
                    sum += task.await.unwrap();
                }
                sum
            }

            struct OnDrop(js_sys::Function);

            impl Drop for OnDrop {
                fn drop(&mut self) {
                    self.0.call0(&JsValue::NULL).unwrap();
                }
            }

            // A plain spawn does not hold its loop: the sibling is dropped
            // with the isolated loop as the host tick that settled the root
            // returns, and its timer is disarmed.
            #[wasm_bindgen(experimental_tokio = "isolated")]
            pub async fn tokio_isolated_cancels(cancelled: js_sys::Function) -> u32 {
                let sibling = OnDrop(cancelled);
                tokio::task::spawn_local(async move {
                    let _sibling = sibling;
                    tokio::time::sleep(std::time::Duration::from_secs(3600)).await;
                });
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
                5
            }

            // A loop let go of inside another loop's tick.
            #[wasm_bindgen(experimental_tokio)]
            pub async fn tokio_drops_loop_in_tick() -> u32 {
                drop(EventLoop::new());
                1
            }

            // A loop from a custom builder as the ambient one, which only
            // the first to be set becomes.
            #[wasm_bindgen]
            pub fn tokio_set_ambient() -> bool {
                let mut builder = tokio::runtime::Builder::new_current_thread();
                let rt = EventLoop::from_builder(builder.enable_time()).unwrap();
                rt.set_ambient().is_ok() && EventLoop::new().set_ambient().is_err()
            }

            // A runtime context the embedder leaves entered, as an
            // `EnterGuard` held for the program's lifetime.
            #[wasm_bindgen]
            pub fn tokio_leak_enter_guard() {
                let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
                std::mem::forget(rt.enter());
                std::mem::forget(rt);
            }

            #[wasm_bindgen]
            extern "C" {
                #[wasm_bindgen(js_name = "jsThrowsNoCatch")]
                fn js_throws_no_catch();
            }

            // A JS exception thrown while a tokio event loop tick polls a
            // task: in the tick on the caller's stack, and in a host tick.
            #[wasm_bindgen(experimental_tokio)]
            pub async fn tokio_throws_in_first_poll() {
                js_throws_no_catch();
            }

            #[wasm_bindgen(experimental_tokio)]
            pub async fn tokio_throws_in_host_tick() {
                tokio::task::yield_now().await;
                js_throws_no_catch();
            }

            extern "C" {
                fn emscripten_exit_with_live_runtime() -> !;
            }

            // Throws Emscripten's `'unwind'`, which keeps the runtime live.
            #[wasm_bindgen(experimental_tokio)]
            pub async fn tokio_unwinds_in_host_tick() {
                tokio::task::yield_now().await;
                unsafe { emscripten_exit_with_live_runtime() }
            }

            #[wasm_bindgen(experimental_tokio = "isolated")]
            pub async fn tokio_isolated(ms: u32) -> u32 {
                tokio::time::sleep(std::time::Duration::from_millis(ms as u64)).await;
                ms * 2
            }

            // Calls `f` in its first poll, then settles on a later tick.
            #[wasm_bindgen(experimental_tokio)]
            pub async fn tokio_first_poll(f: js_sys::Function) -> u32 {
                f.call0(&JsValue::NULL).unwrap();
                tokio::task::yield_now().await;
                1
            }

            #[wasm_bindgen(experimental_tokio = "isolated")]
            pub async fn tokio_isolated_first_poll(f: js_sys::Function) -> u32 {
                f.call0(&JsValue::NULL).unwrap();
                tokio::task::yield_now().await;
                2
            }

            // Settles in its first poll.
            #[wasm_bindgen(experimental_tokio = "isolated")]
            pub async fn tokio_isolated_ready() -> u32 {
                3
            }

            use wasm_bindgen_futures::tokio::EventLoop;

            // Settles while a task it spawned still sleeps, which holds the
            // isolated loop until it calls `done`.
            #[wasm_bindgen(experimental_tokio = "isolated")]
            pub async fn tokio_isolated_extending(ms: u32, done: js_sys::Function) -> u32 {
                EventLoop::current().spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_millis(ms as u64)).await;
                    done.call1(&JsValue::NULL, &ms.into()).unwrap();
                });
                4
            }

            fn current_is_task_loop() -> impl std::future::Future<Output = bool> {
                let here = tokio::runtime::Handle::current().id();
                let there = EventLoop::current().spawn(async { tokio::runtime::Handle::current().id() });
                async move { there.await.unwrap() == here }
            }

            // `EventLoop::current()` in its first poll, which may be inside
            // an `enter`, is its own loop.
            #[wasm_bindgen(experimental_tokio = "isolated")]
            pub async fn tokio_isolated_current() -> bool {
                current_is_task_loop().await
            }

            // Calls `first` in its first poll, then settles on a timer with
            // the id of the runtime it ran on, after checking that
            // `EventLoop::current()` there is that loop.
            #[wasm_bindgen(experimental_tokio)]
            pub async fn tokio_runtime_id(first: js_sys::Function) -> String {
                first.call0(&JsValue::NULL).unwrap();
                tokio::time::sleep(std::time::Duration::from_millis(1)).await;
                if !current_is_task_loop().await {
                    return "current() is not the task's loop".into();
                }
                tokio::runtime::Handle::current().id().to_string()
            }

            thread_local! {
                static LOOPS: std::cell::RefCell<Vec<EventLoop>> = Default::default();
            }

            // A host-owned loop, as one per Durable Object instance.
            #[wasm_bindgen]
            pub fn event_loop_new() -> usize {
                LOOPS.with(|loops| {
                    let mut loops = loops.borrow_mut();
                    loops.push(EventLoop::new());
                    loops.len() - 1
                })
            }

            // Calls `f`, rooting the exports it calls on loop `i`.
            #[wasm_bindgen]
            pub fn under_event_loop(i: usize, f: &js_sys::Function) -> JsValue {
                let rt = LOOPS.with(|loops| loops.borrow()[i].clone());
                rt.enter(|| f.call0(&JsValue::NULL).unwrap())
            }

            fn main() {
                println!("main ran");
            }
            "#,
        );

    // emcc resolves `wasm-bindgen` from PATH: put this workspace's CLI first.
    project.cargo_cmd.env("PATH", path_with_workspace_cli());

    let wasm = project.build();
    let js = wasm.with_extension("js");
    assert!(
        js.is_file(),
        "emcc should emit {} next to the wasm",
        js.display()
    );

    // The `set_on_abort` hook is wired into `Module.onAbort` before the
    // start function runs, so a handler registered from
    // `#[wasm_bindgen(start)]` covers aborts during startup.
    let glue = fs::read_to_string(&js).unwrap();
    let hook_at = glue
        .find("Module['onAbort'] = ")
        .expect("abort hook installed in the glue");
    let start_at = glue
        .find("___wbindgen_start();")
        .expect("start function called from the glue");
    assert!(
        hook_at < start_at,
        "the abort hook must be installed before the start function runs"
    );

    let out_dir = project.root.join("pkg");
    fs::create_dir_all(&out_dir).unwrap();
    fs::copy(&js, out_dir.join("emscripten_end_to_end.js")).unwrap();
    fs::copy(&wasm, out_dir.join("emscripten_end_to_end.wasm")).unwrap();
    fs::write(out_dir.join("package.json"), r#"{ "type": "module" }"#).unwrap();
    fs::write(
        out_dir.join("run.mjs"),
        r#"
        import Module from './emscripten_end_to_end.js';
        const m = await Module();
        const assert = (c, msg) => { if (!c) throw new Error('assertion failed: ' + msg); };

        assert(m.add(2, 3) === 5, 'add');
        assert(m.greet('world') === 'Hello, world!', 'greet');
        const c = new m.Counter(41);
        assert(c.incr() === 42, 'Counter.incr');
        c.free();
        assert(await m.delayed(9) === 10, 'async export');
        assert(Math.abs(m.now_secs() - Date.now() / 1000) < 60, 'SystemTime::now');
        assert(m.call_with_token((t) => t.get() + 1, 41) === 42, 'private class created from Rust');

        // Only the clean API is surfaced: no raw wasm exports or glue.
        for (const name of ['_main', 'main', '__wbindgen_malloc', '___wbindgen_malloc']) {
            assert(m[name] === undefined, 'leaked export ' + name);
        }

        // Two ambient roots share one event loop; the isolated one owns its own.
        const t0 = Date.now();
        const [a, b, iso] = await Promise.all([
            m.tokio_sleep_spawn(30),
            m.tokio_sleep_spawn(40),
            m.tokio_isolated(20),
        ]);
        assert(a === 31 && b === 41 && iso === 40, `tokio results ${a} ${b} ${iso}`);
        assert(Date.now() - t0 >= 35, 'tokio timers actually waited');
        // The ambient loop is reusable after its roots settle.
        assert(await m.tokio_sleep_spawn(1) === 2, 'ambient loop reuse');

        // The first poll runs on the caller's stack.
        for (const first of [m.tokio_first_poll, m.tokio_isolated_first_poll]) {
            let polled = false;
            const p = first(() => { polled = true; });
            assert(polled, 'synchronous first poll');
            assert([1, 2].includes(await p), 'first poll result');
        }
        {
            // The caller's tick runs the root, so spawning it asks no host
            // turn of an idle loop.
            const setImmediate = globalThis.setImmediate;
            let posted = 0;
            globalThis.setImmediate = (...args) => { posted++; return setImmediate(...args); };
            const p = m.tokio_isolated_ready();
            globalThis.setImmediate = setImmediate;
            assert(posted === 0, `host turns posted by a root settling in its first poll: ${posted}`);
            assert(await p === 3, 'isolated root settling in its first poll');
        }

        // A loop-extending task outlives its isolated root.
        {
            let extended = 0, extensionDone;
            const extension = new Promise((resolve) => { extensionDone = resolve; });
            const t0 = Date.now();
            const r = await m.tokio_isolated_extending(20, (ms) => { extended = ms; extensionDone(); });
            assert(r === 4 && extended === 0, 'isolated root settles before its extension');
            await extension;
            assert(extended === 20 && Date.now() - t0 >= 15, 'extension ran on its timer');
        }
        assert(await m.tokio_isolated_current(), 'current() in an isolated task');

        // Host-owned loops: each its own runtime, shared by its roots, and
        // the ambient loop again outside them.
        {
            const ambient = await m.tokio_runtime_id(() => {});
            const loops = [m.event_loop_new(), m.event_loop_new()];
            const under = (i, first = () => {}) =>
                m.under_event_loop(loops[i], () => m.tokio_runtime_id(first));
            let polled = false;
            const p = under(0, () => { polled = true; });
            assert(polled, 'synchronous first poll on a host loop');
            const [a0, b0, a1, amb] = await Promise.all([p, under(1), under(0), m.tokio_runtime_id(() => {})]);
            assert(a0 === a1, `roots under one handle share a runtime: ${a0} ${a1}`);
            assert(new Set([a0, b0, ambient]).size === 3, `distinct runtimes: ${a0} ${b0} ${ambient}`);
            assert(amb === ambient, 'the ambient loop outside enter');
            assert(await m.under_event_loop(loops[0], () => m.tokio_isolated_current()),
                'current() in a task is its loop, not the entered one');
        }

        // An export invoked from a task's first poll, where no tick can
        // nest, is queued: on the loop being ticked, or on a fresh one.
        for (const first of [m.tokio_first_poll, m.tokio_isolated_first_poll]) {
            let nested;
            await first(() => {
                let polled = false;
                nested = [
                    m.tokio_sleep_spawn(1),
                    m.tokio_isolated(1),
                    m.tokio_first_poll(() => { polled = true; }),
                ];
                assert(!polled, 'a nested schedule only queues');
            });
            assert((await Promise.all(nested)).join() === '2,2,1', 'nested schedules');
        }

        // The loop is driven by the host: a wake from a promise while idle,
        // and a host turn between the batches of a busy loop.
        assert(await m.tokio_host_wake(new Promise((r) => setTimeout(() => r(6), 10))) === 7, 'host wake');
        {
            let turned = false;
            setTimeout(() => { turned = true; }, 1);
            assert(await m.tokio_batches(() => turned) === 19900, 'batches yield to the host');
        }
        {
            let cancelled = false;
            assert(await m.tokio_isolated_cancels(() => { cancelled = true; }) === 5, 'isolated root');
            assert(cancelled, 'an isolated loop drops its other tasks as its root settles');
        }

        // A loop dropped inside another loop's tick shuts down in place.
        assert(await m.tokio_drops_loop_in_tick() === 1, 'loop dropped in a tick');

        const settles = (p) => Promise.race([p, new Promise((r) => setTimeout(() => r('stalled'), 5000))]);
        const later = (v) => new Promise((r) => setTimeout(() => r(v), 10));
        {
            const m2 = await Module({ print() {} });
            assert(m2.tokio_set_ambient() === true, 'set_ambient takes the first loop only');
            assert(await settles(m2.tokio_host_wake(later(6))) === 7, 'host wake on a custom ambient loop');
            assert(await settles(m2.tokio_sleep_spawn(1)) === 2, 'timers on a custom ambient loop');
        }

        // Only a runtime being driven holds ticks back: one whose context
        // is merely entered does not.
        {
            const m2 = await Module({ print() {} });
            m2.tokio_leak_enter_guard();
            assert(await settles(m2.tokio_host_wake(later(6))) === 7, 'host wake under an entered runtime context');
        }

        // With `panic=abort` a panic goes through libc abort to emscripten's
        // abort(); `set_on_abort` is hooked into Module.onAbort, so it fires
        // here too, even though this build has no exception handling and no
        // embedder onAbort was passed.
        let hookCalls = 0;
        globalThis.rustAbortHook = () => { hookCalls++; };
        m.install_abort_hook();
        let panicked;
        try { m.panic_now(); } catch (e) { panicked = e; }
        assert(panicked instanceof WebAssembly.RuntimeError, `panic=abort panic surfaces as RuntimeError, got ${panicked}`);
        assert(hookCalls === 1, `rust abort hook calls ${hookCalls}`);

        // Emscripten doesn't refuse calls into an aborted instance; a later
        // abort doesn't run the handler a second time.
        try { m.panic_now(); } catch (_) {}
        assert(hookCalls === 1, `rust abort hook calls after a second abort ${hookCalls}`);

        // A JS exception passing through a tokio event loop tick aborts.
        // `panic=abort` runs no drops as it passes, which would leave the
        // runtime entered and every later tick refused.
        {
            globalThis.jsThrowsNoCatch = () => { throw new TypeError('no catch'); };
            const aborts = [];
            const options = () => ({ print() {}, printErr() {}, onAbort(what) { aborts.push(what); } });
            const m2 = await Module(options());
            let err;
            try { await m2.tokio_throws_in_first_poll(); } catch (e) { err = e; }
            assert(err instanceof WebAssembly.RuntimeError, `a throw in the first poll aborts, got ${err}`);
            assert(aborts.length === 1, `onAbort calls for the first poll: ${aborts.length}`);

            const m3 = await Module(options());
            aborts.length = 0;
            const uncaught = new Promise((resolve) => process.once('uncaughtException', resolve));
            m3.tokio_throws_in_host_tick();
            err = await uncaught;
            assert(err instanceof WebAssembly.RuntimeError, `a throw in a host tick aborts, got ${err}`);
            assert(aborts.length === 1, `onAbort calls for the host tick: ${aborts.length}`);
            // Emscripten fails the process for an exception out of a callback.
            assert(process.exitCode === 1, `exit code after the abort: ${process.exitCode}`);
            process.exitCode = 0;

            // `'unwind'` through a tick aborts too: the runtime stays live, and
            // the tick's guards are left held.
            const m4 = await Module(options());
            aborts.length = 0;
            const unwound = new Promise((resolve) => process.once('uncaughtException', resolve));
            m4.tokio_unwinds_in_host_tick();
            err = await Promise.race([unwound, new Promise((r) => setTimeout(() => r('no abort'), 100))]);
            assert(err instanceof WebAssembly.RuntimeError, `'unwind' in a host tick aborts, got ${err}`);
            assert(aborts.length === 1, `onAbort calls for 'unwind': ${aborts.length}`);
            process.exitCode = 0;
        }

        console.log('ok');
        "#,
    )
    .unwrap();

    Command::new("node")
        .arg("run.mjs")
        .current_dir(&out_dir)
        .assert()
        .success()
        .stdout(str::contains("main ran"))
        .stdout(str::contains("ok\n"));
}

/// A loop holds the Emscripten runtime while it has tasks, so with
/// `-sEXIT_RUNTIME` a `main` that returns with work in flight doesn't exit
/// under it, and the runtime exits once the loop goes idle.
#[test]
fn emscripten_end_to_end_tokio_keepalive() {
    run_emscripten_tokio_exit_runtime(
        "emscripten_end_to_end_tokio_keepalive",
        r#"
            use wasm_bindgen::prelude::*;
            use wasm_bindgen_futures::tokio::EventLoop;

            #[wasm_bindgen]
            extern "C" {
                #[wasm_bindgen(js_name = "lateWork")]
                fn late_work() -> js_sys::Promise;
                #[wasm_bindgen(js_name = "lateDone")]
                fn late_done();
            }

            fn main() {
                // Detached, and waiting on the host alone: no timer or
                // descriptor of its own holds the runtime.
                drop(EventLoop::current().spawn(async {
                    wasm_bindgen_futures::JsFuture::from(late_work()).await.unwrap();
                    late_done();
                }));
            }
            "#,
        r#"
        import Module from './{name}.js';
        const assert = (c, msg) => { if (!c) throw new Error('assertion failed: ' + msg); };
        const turns = () => new Promise((r) => setTimeout(r, 20));

        let release, done = false, exited;
        globalThis.lateWork = () => new Promise((r) => { release = r; });
        globalThis.lateDone = () => { done = true; };
        await Module({ onExit(code) { exited = code; } });

        await turns();
        assert(release !== undefined && !done, 'main returned with the task in flight');
        assert(exited === undefined, `the loop holds the runtime, exited with ${exited}`);

        release();
        await turns();
        assert(done, 'the task ran after main returned');
        assert(exited === 0, `the runtime exits once the loop is idle, got ${exited}`);

        console.log('ok');
        "#,
    );
}

/// `std::process::exit` in a task polled by a host tick exits the program:
/// Emscripten's `ExitStatus` passes through the tick.
#[test]
fn emscripten_end_to_end_tokio_exit_in_task() {
    run_emscripten_tokio_exit_runtime(
        "emscripten_end_to_end_tokio_exit_in_task",
        r#"
            use wasm_bindgen::prelude::*;
            use wasm_bindgen_futures::tokio::EventLoop;

            #[wasm_bindgen]
            extern "C" {
                #[wasm_bindgen(js_name = "exitLater")]
                fn exit_later() -> js_sys::Promise;
            }

            fn main() {
                drop(EventLoop::current().spawn(async {
                    wasm_bindgen_futures::JsFuture::from(exit_later()).await.unwrap();
                    std::process::exit(7);
                }));
            }
            "#,
        r#"
        import Module from './{name}.js';
        const assert = (c, msg) => { if (!c) throw new Error('assertion failed: ' + msg); };
        let release, exited, aborted;
        globalThis.exitLater = () => new Promise((r) => { release = r; });
        const turns = () => new Promise((r) => setTimeout(r, 20));
        await Module({ onExit(code) { exited = code; }, onAbort(what) { aborted = what; } });
        await turns();
        release();
        await turns();
        assert(aborted === undefined, `exit in a task aborted: ${aborted}`);
        // The loop's tasks keep the runtime alive, so Emscripten halts
        // without exiting it and `onExit` doesn't run.
        assert(exited === undefined, `onExit with the runtime kept alive: ${exited}`);
        assert(process.exitCode === 7, `process exit code: ${process.exitCode}`);
        process.exitCode = 0;
        console.log('ok');
        "#,
    );
}

/// Builds `main_rs` as an `experimental_tokio` program linked with
/// `-sEXIT_RUNTIME` and runs `run_mjs` (a format string with `{name}`) on it.
fn run_emscripten_tokio_exit_runtime(name: &str, main_rs: &str, run_mjs: &str) {
    if !require_emcc(name) {
        return;
    }

    let mut project = Project::new(name);
    project.target("wasm32-unknown-emscripten");
    project
        .file(
            "Cargo.toml",
            &format!(
                r#"
                [package]
                name = "{name}"
                version = "0.0.0"
                edition = "2021"

                [dependencies]
                wasm-bindgen = {{ path = "{root}" }}
                wasm-bindgen-futures = {{ path = "{root}/crates/futures" }}
                js-sys = {{ path = "{root}/crates/js-sys" }}
                tokio = {{ version = "1.55", default-features = false, features = ["rt", "time"] }}

                [workspace]
                "#,
                root = REPO_ROOT.display(),
            ),
        )
        .file(
            ".cargo/config.toml",
            r#"
            [target.wasm32-unknown-emscripten]
            rustflags = [
              "-Cpanic=abort",
              "-Cllvm-args=-enable-emscripten-cxx-exceptions=0",
              "-Crelocation-model=static",
              "--cfg=wasm_bindgen_unstable_tokio",
              "--cfg=tokio_unstable",
              "-Clink-arg=-sWASM_BINDGEN",
              "-Clink-arg=-Wno-experimental",
              "-Clink-arg=-sERROR_ON_UNDEFINED_SYMBOLS=0",
              "-Clink-arg=-sMODULARIZE",
              "-Clink-arg=-sEXPORT_ES6",
              "-Clink-arg=-sEXIT_RUNTIME",
            ]
            "#,
        )
        .file("src/main.rs", main_rs);

    project.cargo_cmd.env("PATH", path_with_workspace_cli());

    let wasm = project.build();
    let js = wasm.with_extension("js");
    let out_dir = project.root.join("pkg");
    fs::create_dir_all(&out_dir).unwrap();
    fs::copy(&js, out_dir.join(format!("{name}.js"))).unwrap();
    fs::copy(&wasm, out_dir.join(format!("{name}.wasm"))).unwrap();
    fs::write(out_dir.join("package.json"), r#"{ "type": "module" }"#).unwrap();
    fs::write(out_dir.join("run.mjs"), run_mjs.replace("{name}", name)).unwrap();

    Command::new("node")
        .arg("run.mjs")
        .current_dir(&out_dir)
        .assert()
        .success()
        .stdout(str::contains("ok\n"));
}

const EMSCRIPTEN_PRE_INIT_MAIN: &str = r#"
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
    use std::sync::OnceLock;
    use wasm_bindgen::prelude::*;

    static RUNS: AtomicU32 = AtomicU32::new(0);
    static STARTED: AtomicBool = AtomicBool::new(false);
    static SAW_START: AtomicBool = AtomicBool::new(false);
    static TABLE: OnceLock<Vec<u32>> = OnceLock::new();

    #[used]
    #[link_section = "__wasm_bindgen_pre_init"]
    static PRE_INIT: [u8; 5] = *b"init\0";

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = console)]
        fn log(data: &str);
    }

    #[no_mangle]
    pub extern "C" fn init() {
        RUNS.fetch_add(1, SeqCst);
        SAW_START.store(STARTED.load(SeqCst), SeqCst);
        TABLE.get_or_init(|| (0..100).map(|i| i * i).collect());
        if cfg!(feature = "call_js") {
            log("from init");
        }
    }

    #[wasm_bindgen(start)]
    fn start() {
        STARTED.store(true, SeqCst);
    }

    #[wasm_bindgen]
    pub fn report() -> String {
        format!(
            "{} {} {}",
            RUNS.load(SeqCst),
            SAW_START.load(SeqCst),
            TABLE.get().map(|t| t[12]).unwrap_or(0)
        )
    }

    fn main() {}
"#;

/// Builds [`EMSCRIPTEN_PRE_INIT_MAIN`] with emcc, optimized and with the
/// names minified, as a crate listing its pre-init export does, with the
/// snapshot asked for, and returns the directory with its glue and module.
fn emscripten_pre_init_project(name: &str, call_js: bool) -> PathBuf {
    let mut project = Project::new(name);
    project.target("wasm32-unknown-emscripten");
    project
        .file(
            "Cargo.toml",
            &format!(
                r#"
                [package]
                name = "{name}"
                version = "0.0.0"
                edition = "2021"

                [dependencies]
                wasm-bindgen = {{ path = "{root}" }}

                [features]
                default = [{default}]
                call_js = []

                [profile.dev]
                debug = false

                [workspace]
                "#,
                root = REPO_ROOT.display(),
                default = if call_js { "\"call_js\"" } else { "" },
            ),
        )
        .file(
            ".cargo/config.toml",
            r#"
            [target.wasm32-unknown-emscripten]
            rustflags = [
              "-Cpanic=abort",
              "-Cllvm-args=-enable-emscripten-cxx-exceptions=0",
              "-Crelocation-model=static",
              "-Clink-arg=-sWASM_BINDGEN",
              "-Clink-arg=-Wno-experimental",
              "-Clink-arg=-sMODULARIZE",
              "-Clink-arg=-sEXPORT_ES6",
              "-Clink-arg=-O3",
            ]
            "#,
        )
        .file("src/main.rs", EMSCRIPTEN_PRE_INIT_MAIN);
    project
        .cargo_cmd
        .env("PATH", path_with_workspace_cli())
        .env("WASM_BINDGEN_PRE_INIT_SNAPSHOT", "1");
    let wasm = project.build();
    let out_dir = project.root.join("pkg");
    fs::create_dir_all(&out_dir).unwrap();
    fs::copy(wasm.with_extension("js"), out_dir.join("app.js")).unwrap();
    fs::copy(&wasm, out_dir.join(format!("{name}.wasm"))).unwrap();
    fs::write(out_dir.join("package.json"), r#"{ "type": "module" }"#).unwrap();
    // Run as is, then with the snapshot hook set, which saves the snapshot
    // it's given and stops.
    fs::write(
        out_dir.join("run.mjs"),
        "import Module from './app.js';\nconsole.log((await Module()).report());\n",
    )
    .unwrap();
    fs::write(
        out_dir.join("snapshot.mjs"),
        r#"
        import fs from 'node:fs';
        import Module from './app.js';
        globalThis[Symbol.for('wasm-bindgen.pre-init-snapshot')] = (snapshot) => {
            fs.writeFileSync('snapshot.bin', snapshot);
            process.exit(0);
        };
        await Module();
        throw new Error('the glue started without handing over the snapshot');
        "#,
    )
    .unwrap();
    out_dir
}

fn node_in(dir: &Path, script: &str) -> std::process::Output {
    Command::new("node")
        .arg(script)
        .current_dir(dir)
        .output()
        .unwrap()
}

/// Pre-init on Emscripten, where emcc runs wasm-bindgen: the listed export
/// runs once, before the start function, from the export the glue calls,
/// and the snapshot the glue hands its hook, written into emcc's optimized
/// output by `--experimental-pre-init-write-snapshot`, starts the module
/// with that work done.
#[test]
fn emscripten_end_to_end_pre_init() {
    let name = "emscripten_end_to_end_pre_init";
    if !require_emcc(name) {
        return;
    }
    let out_dir = emscripten_pre_init_project(name, false);

    let output = node_in(&out_dir, "run.mjs");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "1 false 144\n");

    let output = node_in(&out_dir, "snapshot.mjs");
    assert!(output.status.success(), "{output:?}");
    let wasm = out_dir.join(format!("{name}.wasm"));
    let before = fs::read(&wasm).unwrap();
    wasm_bindgen_cli::wasm_bindgen::run_cli_with_args([
        "wasm-bindgen".as_ref(),
        "--experimental-pre-init-write-snapshot".as_ref(),
        out_dir.join("snapshot.bin").as_os_str(),
        wasm.as_os_str(),
    ])
    .unwrap();
    assert_ne!(fs::read(&wasm).unwrap(), before);

    // The count comes from the snapshot: the function didn't run again.
    let output = node_in(&out_dir, "run.mjs");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "1 false 144\n");
}

/// A pre-init function that calls one of wasm-bindgen's imports aborts the
/// module, naming the function, whether it runs at instantiation or for the
/// snapshot.
#[test]
fn emscripten_end_to_end_pre_init_calling_js_aborts() {
    let name = "emscripten_end_to_end_pre_init_calling_js_aborts";
    if !require_emcc(name) {
        return;
    }
    let out_dir = emscripten_pre_init_project(name, true);
    for script in ["run.mjs", "snapshot.mjs"] {
        let output = node_in(&out_dir, script);
        assert!(!output.status.success(), "{script}: {output:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("pre-init: init called JavaScript"),
            "{script}: {stderr}"
        );
        assert!(!out_dir.join("snapshot.bin").exists(), "{script}");
    }
}

/// Tokio's `net` on an `experimental_tokio` event loop. With the I/O driver
/// the loop has a reactor, and is ticked by the readiness listener on its
/// epoll descriptor rather than by `on_work_available`: every accept, read
/// and write here completes on a host readiness callback. Needs an emcc
/// with the epoll listeners (6.0.12) and `-sNODERAWSOCKETS`; skipped
/// otherwise.
#[test]
fn emscripten_end_to_end_tokio_net() {
    let name = "emscripten_end_to_end_tokio_net";
    if !require_emcc(name) {
        return;
    }
    let emcc = fs::canonicalize(which("emcc").unwrap()).unwrap();
    let emscripten = emcc.parent().unwrap();
    let has = |file: &str, needle: &str| {
        fs::read_to_string(emscripten.join(file)).is_ok_and(|s| s.contains(needle))
    };
    if !has(
        "system/include/emscripten/epoll.h",
        "emscripten_epoll_listener_add",
    ) || !has("src/settings.js", "NODERAWSOCKETS")
    {
        eprintln!("skipping {name}: `emcc` lacks the epoll listeners or NODERAWSOCKETS");
        return;
    }

    let mut project = Project::new(name);
    project.target("wasm32-unknown-emscripten");
    project
        .file(
            "Cargo.toml",
            &format!(
                r#"
                [package]
                name = "{name}"
                version = "0.0.0"
                edition = "2021"

                [dependencies]
                wasm-bindgen = {{ path = "{root}" }}
                wasm-bindgen-futures = {{ path = "{root}/crates/futures" }}
                js-sys = {{ path = "{root}/crates/js-sys" }}
                tokio = {{ version = "1.55", default-features = false, features = ["rt", "time", "net", "io-util"] }}

                [workspace]
                "#,
                root = REPO_ROOT.display(),
            ),
        )
        .file(
            ".cargo/config.toml",
            r#"
            [target.wasm32-unknown-emscripten]
            rustflags = [
              "-Cpanic=abort",
              "-Cllvm-args=-enable-emscripten-cxx-exceptions=0",
              "-Crelocation-model=static",
              "--cfg=wasm_bindgen_unstable_tokio",
              "--cfg=tokio_unstable",
              "-Clink-arg=-sWASM_BINDGEN",
              "-Clink-arg=-Wno-experimental",
              "-Clink-arg=-sNODERAWSOCKETS",
              "-Clink-arg=-sMODULARIZE",
              "-Clink-arg=-sEXPORT_ES6",
            ]
            "#,
        )
        .file(
            "src/main.rs",
            r#"
            use std::net::SocketAddr;
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            use tokio::net::{TcpListener, TcpStream};
            use wasm_bindgen::prelude::*;

            async fn listen() -> (TcpListener, SocketAddr) {
                let listener = TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], 0)))
                    .await
                    .unwrap();
                let addr = listener.local_addr().unwrap();
                (listener, addr)
            }

            // A round trip between a server task and the root.
            #[wasm_bindgen(experimental_tokio)]
            pub async fn round_trip() -> String {
                let (listener, addr) = listen().await;
                let server = tokio::spawn(async move {
                    let (mut sock, _) = listener.accept().await.unwrap();
                    let mut buf = [0u8; 5];
                    sock.read_exact(&mut buf).await.unwrap();
                    sock.write_all(b"world").await.unwrap();
                    String::from_utf8(buf.to_vec()).unwrap()
                });
                let mut sock = TcpStream::connect(addr).await.unwrap();
                sock.write_all(b"hello").await.unwrap();
                let mut buf = [0u8; 5];
                sock.read_exact(&mut buf).await.unwrap();
                format!("{} {}", server.await.unwrap(), String::from_utf8_lossy(&buf))
            }

            // A server whose client is a host socket, connecting once the
            // loop is idle with no timer pending: only readiness ticks it.
            #[wasm_bindgen(experimental_tokio = "isolated")]
            pub async fn serve_once(listening: js_sys::Function) -> String {
                let (listener, addr) = listen().await;
                listening.call1(&JsValue::NULL, &addr.port().into()).unwrap();
                let (mut sock, _) = listener.accept().await.unwrap();
                let mut buf = Vec::new();
                sock.read_to_end(&mut buf).await.unwrap();
                String::from_utf8(buf).unwrap()
            }

            fn main() {
                println!("main ran");
            }
            "#,
        );

    project.cargo_cmd.env("PATH", path_with_workspace_cli());

    let wasm = project.build();
    let js = wasm.with_extension("js");
    let out_dir = project.root.join("pkg");
    fs::create_dir_all(&out_dir).unwrap();
    fs::copy(&js, out_dir.join(format!("{name}.js"))).unwrap();
    fs::copy(&wasm, out_dir.join(format!("{name}.wasm"))).unwrap();
    fs::write(out_dir.join("package.json"), r#"{ "type": "module" }"#).unwrap();
    fs::write(
        out_dir.join("run.mjs"),
        format!(
            r#"
        import net from 'node:net';
        import Module from './{name}.js';
        const m = await Module();
        const assert = (c, msg) => {{ if (!c) throw new Error('assertion failed: ' + msg); }};
        // A loop that misses readiness leaves its sockets open and never exits.
        const stalled = setTimeout(() => {{ console.error('the event loop stalled'); process.exit(1); }}, 20000);

        assert(await m.round_trip() === 'hello world', 'round trip');
        assert(await m.round_trip() === 'hello world', 'the ambient loop is reusable');

        const served = m.serve_once((port) => {{
            setTimeout(() => {{
                const client = net.connect(port, '127.0.0.1');
                client.on('connect', () => client.end('late'));
            }}, 50);
        }});
        assert(await served === 'late', 'a host client');
        clearTimeout(stalled);

        console.log('ok');
        "#
        ),
    )
    .unwrap();

    Command::new("node")
        .arg("run.mjs")
        .current_dir(&out_dir)
        .assert()
        .success()
        .stdout(str::contains("main ran"))
        .stdout(str::contains("ok\n"));
}

/// `panic=unwind` across the wasm-bindgen boundary on emscripten, which is
/// that target's default strategy (no `-Zbuild-std` needed). rustc links with
/// `-fwasm-exceptions`, so panics are C++ exceptions in the legacy
/// `try`/`catch` dialect; the CLI's catch wrappers and shadow-stack restore
/// pass run on top of that.
///
/// The `wasm-bindgen-test` harness only checks the generated library on this
/// target, so this script is the runtime coverage for unwinding here. It
/// exercises the same observable contract as the wasm32-unknown-unknown
/// unwind tests: panics in an export, a method, an owned `Closure` called
/// from JS, a stack `&mut dyn FnMut` reached through an import, and an async
/// export all surface as `PanicError` (a rejection for the async one) with
/// the instance, object and closure still usable afterwards; `catch` imports
/// work; a JS exception from a non-`catch` import propagates unchanged
/// through Rust frames; and the shadow stack doesn't drift across escaping
/// panics on any of those paths. Emscripten's `exit()` passes through as
/// its `ExitStatus`, while a trap goes to Emscripten's own `abort()`
/// (`Module.onAbort`, `ABORT`, `RuntimeError`) rather than wasm-bindgen's
/// termination machinery.
#[test]
fn emscripten_end_to_end_unwind_legacy() {
    emscripten_unwind_end_to_end("emscripten_end_to_end_unwind_legacy", EhDialect::Legacy);
}

/// The same contract with the standardized (`exnref`) exception-handling
/// instructions, the way the guide describes: `-sWASM_LEGACY_EXCEPTIONS=0`
/// switches emcc's system libraries, and `-Cllvm-args=-wasm-use-legacy-eh=0`
/// plus a `-Zbuild-std` rebuild of `std` (the prebuilt one is legacy) do the
/// same for the Rust side. The CLI then emits its wrappers as `try_table`.
/// Skipped when there is no nightly with `rust-src`. The `node` on `PATH`
/// must support `exnref` (Node 22.22.3+ / 24.15.0+); that isn't probed, so
/// an older node fails the run step rather than skipping.
#[test]
fn emscripten_end_to_end_unwind_exnref() {
    emscripten_unwind_end_to_end("emscripten_end_to_end_unwind_exnref", EhDialect::Exnref);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EhDialect {
    Legacy,
    Exnref,
}

/// Whether `rustup run nightly` resolves to a toolchain carrying `rust-src`
/// (needed by `-Zbuild-std`).
fn nightly_has_rust_src() -> bool {
    let Ok(out) = Command::new("rustup")
        .args(["run", "nightly", "rustc", "--print", "sysroot"])
        .output()
    else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let sysroot = String::from_utf8_lossy(&out.stdout).trim().to_string();
    Path::new(&sysroot)
        .join("lib/rustlib/src/rust/library/std/Cargo.toml")
        .is_file()
}

fn emscripten_unwind_end_to_end(name: &str, dialect: EhDialect) {
    if !require_emcc(name) {
        return;
    }
    if dialect == EhDialect::Exnref && !nightly_has_rust_src() {
        eprintln!("skipping {name}: no nightly toolchain with `rust-src` for -Zbuild-std");
        return;
    }

    let mut project = Project::new(name);
    project.target("wasm32-unknown-emscripten");
    let rustflags = match dialect {
        // The documented `panic=unwind` configuration.
        EhDialect::Legacy => "",
        EhDialect::Exnref => {
            r#""-Cllvm-args=-wasm-use-legacy-eh=0",
              "-Clink-arg=-sWASM_LEGACY_EXCEPTIONS=0","#
        }
    };
    project
        .file(
            "Cargo.toml",
            &format!(
                r#"
                [package]
                name = "{name}"
                version = "0.0.0"
                edition = "2021"

                [dependencies]
                wasm-bindgen = {{ path = "{root}" }}
                wasm-bindgen-futures = {{ path = "{root}/crates/futures" }}
                js-sys = {{ path = "{root}/crates/js-sys" }}
                tokio = {{ version = "1.55", default-features = false, features = ["rt"] }}

                [workspace]
                "#,
                root = REPO_ROOT.display(),
            ),
        )
        .file(
            ".cargo/config.toml",
            &format!(
                r#"
            [target.wasm32-unknown-emscripten]
            rustflags = [
              {rustflags}
              "-Crelocation-model=static",
              "-Clink-arg=-sWASM_BINDGEN",
              "-Clink-arg=-Wno-experimental",
              "-Clink-arg=-sMODULARIZE",
              "-Clink-arg=-sEXPORT_ES6",
            ]
            "#
            ),
        )
        .file(
            "src/main.rs",
            r#"
            use wasm_bindgen::prelude::*;

            #[wasm_bindgen]
            extern "C" {
                #[wasm_bindgen(catch, js_name = "jsThrows")]
                fn js_throws() -> Result<(), JsValue>;
                #[wasm_bindgen(js_name = "jsThrowsNoCatch")]
                fn js_throws_no_catch();
                #[wasm_bindgen(js_name = "callTwice")]
                fn call_twice(f: &mut dyn FnMut(u32) -> u32) -> JsValue;
            }

            #[wasm_bindgen]
            pub fn maybe_panic(x: u32) -> u32 {
                if x == 0 {
                    panic!("boom");
                }
                x + 1
            }

            #[wasm_bindgen]
            pub fn call_catch() -> String {
                match js_throws() {
                    Ok(()) => "ok".to_string(),
                    Err(e) => e.as_string().unwrap_or_else(|| format!("{e:?}")),
                }
            }

            #[wasm_bindgen]
            pub fn call_no_catch() {
                js_throws_no_catch();
            }

            #[wasm_bindgen]
            pub fn sp_now() -> u32 {
                let x = 0u32;
                std::hint::black_box(&x as *const u32 as u32)
            }

            #[wasm_bindgen]
            pub fn sp_leak_panic(v: u32) {
                let buf = [v; 64];
                std::hint::black_box(&buf);
                panic!("leak {}", buf[0]);
            }

            #[wasm_bindgen]
            pub fn trap() {
                std::arch::wasm32::unreachable()
            }

            #[wasm_bindgen]
            pub fn call_abort() {
                std::process::abort()
            }

            // A JS exception thrown while a tokio event loop tick polls a
            // task: in the tick on the caller's stack, and in a host tick.
            #[wasm_bindgen(experimental_tokio)]
            pub async fn tokio_throws_in_first_poll() {
                js_throws_no_catch();
            }

            #[wasm_bindgen(experimental_tokio)]
            pub async fn tokio_throws_in_host_tick() {
                tokio::task::yield_now().await;
                js_throws_no_catch();
            }

            #[wasm_bindgen]
            extern "C" {
                #[wasm_bindgen(js_name = "rustAbortHook")]
                fn rust_abort_hook();
            }

            #[wasm_bindgen]
            pub fn install_abort_hook() -> bool {
                wasm_bindgen::handler::set_on_abort(|| rust_abort_hook()).is_none()
            }

            /// A handler that itself aborts, which must not recurse through
            /// `Module.onAbort`.
            #[wasm_bindgen]
            pub fn install_aborting_abort_hook() {
                wasm_bindgen::handler::set_on_abort(|| {
                    rust_abort_hook();
                    std::process::abort()
                });
            }

            // Emscripten's exit path unwinds (it throws an `ExitStatus` from
            // JS), so it has to be bound as `C-unwind`. `std::process::exit`
            // goes through `libc::exit`, which std declares `extern "C"`
            // (and rustc rejects redeclaring it with another ABI), so
            // rustc's forced abort on unwinding through it traps before the
            // exception reaches JS; `emscripten_force_exit` has no such
            // declaration and can be bound as unwinding.
            #[wasm_bindgen]
            pub fn call_exit(code: i32) {
                extern "C-unwind" {
                    fn emscripten_force_exit(code: i32) -> !;
                }
                unsafe { emscripten_force_exit(code) }
            }

            // A JS exception thrown by an Emscripten library import, which
            // isn't catch-wrapped by wasm-bindgen.
            #[wasm_bindgen]
            pub fn call_emscripten_throw() {
                extern "C-unwind" {
                    fn emscripten_throw_string(s: *const std::ffi::c_char) -> !;
                }
                unsafe { emscripten_throw_string(c"from emscripten".as_ptr()) }
            }

            #[wasm_bindgen]
            pub struct Counter {
                n: u32,
            }

            #[wasm_bindgen]
            impl Counter {
                #[wasm_bindgen(constructor)]
                pub fn new(n: u32) -> Counter {
                    Counter { n }
                }

                pub fn incr(&mut self) -> u32 {
                    self.n += 1;
                    self.n
                }

                pub fn panic_if_odd(&mut self) {
                    if self.n % 2 == 1 {
                        panic!("odd: {}", self.n);
                    }
                }
            }

            /// An owned closure handed to JS; panics when called with 0.
            #[wasm_bindgen]
            pub fn make_closure() -> JsValue {
                let f = Closure::<dyn Fn(u32) -> u32>::own(|x| {
                    if x == 0 {
                        panic!("closure boom");
                    }
                    x * 2
                });
                f.into_js_value()
            }

            /// export -> import -> stack closure: JS calls the `&mut dyn FnMut`
            /// twice, the second call panics inside the closure. Stack
            /// closures are unwind-safe by construction, so the captured
            /// `&mut` counter is wrapped in `AssertUnwindSafe` and moved in.
            #[wasm_bindgen]
            pub fn stack_closure_roundtrip() -> JsValue {
                let mut calls = 0u32;
                let mut calls_ref = std::panic::AssertUnwindSafe(&mut calls);
                call_twice(&mut move |x: u32| -> u32 {
                    **calls_ref += 1;
                    if x == 0 {
                        panic!("stack closure boom");
                    }
                    x + **calls_ref
                })
            }

            #[wasm_bindgen]
            pub async fn async_maybe_panic(x: u32) -> u32 {
                let p = js_sys::Promise::resolve(&JsValue::from(x));
                let v = wasm_bindgen_futures::JsFuture::from(p).await.unwrap();
                let v = v.as_f64().unwrap() as u32;
                if v == 0 {
                    panic!("async boom");
                }
                v + 1
            }

            fn main() {
                println!("main ran");
            }
            "#,
        );

    project.cargo_cmd.env("PATH", path_with_workspace_cli());
    if dialect == EhDialect::Exnref {
        project
            .cargo_cmd
            .env("RUSTUP_TOOLCHAIN", "nightly")
            .arg("-Zbuild-std=std,panic_unwind");
    }

    let wasm = project.build();
    let js = wasm.with_extension("js");
    assert!(js.is_file(), "emcc should emit {}", js.display());

    // The transformed module is entirely in the requested dialect and carries
    // the catch wrappers and shadow-stack wrappers.
    let bytes = fs::read(&wasm).unwrap();
    let wat = wasmprinter::print_bytes(&bytes).unwrap();
    let (has_legacy, has_modern) = (wat.contains(" try "), wat.contains("try_table"));
    match dialect {
        EhDialect::Legacy => {
            assert!(has_legacy, "module should use legacy EH");
            assert!(!has_modern, "legacy module must not contain `try_table`");
        }
        EhDialect::Exnref => {
            assert!(has_modern, "module should use exnref EH");
            assert!(!has_legacy, "exnref module must not contain legacy `try`");
        }
    }
    assert!(
        wat.contains("catch wrapper"),
        "imports should be wrapped by the catch-handler pass"
    );
    assert!(
        wat.contains("sp wrapper"),
        "exports should be wrapped by the shadow-stack restore pass"
    );

    let out_dir = project.root.join("pkg");
    fs::create_dir_all(&out_dir).unwrap();
    fs::copy(&js, out_dir.join(format!("{name}.js"))).unwrap();
    fs::copy(&wasm, out_dir.join(format!("{name}.wasm"))).unwrap();
    fs::write(out_dir.join("package.json"), r#"{ "type": "module" }"#).unwrap();
    fs::write(
        out_dir.join("run.mjs"),
        format!(
            r#"
        import Module from './{name}.js';
        const assert = (c, msg) => {{ if (!c) throw new Error('assertion failed: ' + msg); }};

        globalThis.jsThrows = () => {{ throw new Error('from js'); }};
        globalThis.jsThrowsNoCatch = () => {{ throw new TypeError('no catch'); }};
        // Calls a Rust stack closure twice, the second time with 0 so it
        // panics; reports what each call did.
        globalThis.callTwice = (f) => {{
            const first = f(5);
            let second;
            try {{ f(0); second = 'returned'; }} catch (e) {{ second = e.name + ': ' + e.message; }}
            return {{ first, second }};
        }};
        let aborts = [];

        // Silence the panic message the Rust default hook prints.
        const m = await Module({{ printErr() {{}}, onAbort(what) {{ aborts.push(what); }} }});

        assert(m.maybe_panic(1) === 2, 'plain call');

        // A panic becomes a PanicError and the instance survives.
        let err;
        try {{ m.maybe_panic(0); }} catch (e) {{ err = e; }}
        assert(err instanceof Error, 'panic throws an Error');
        assert(err.name === 'PanicError', `panic error name ${{err.name}}`);
        assert(err.message === 'boom', `panic message ${{err.message}}`);
        assert(m.maybe_panic(41) === 42, 'instance usable after panic');
        let err2;
        try {{ m.maybe_panic(0); }} catch (e) {{ err2 = e; }}
        assert(Object.getPrototypeOf(err2) === Object.getPrototypeOf(err), 'one PanicError class');

        // `catch` imports hand the JS exception to Rust as an Err.
        assert(m.call_catch().includes('from js'), 'catch import');

        // A non-`catch` import's exception propagates through Rust unchanged.
        let passthrough;
        try {{ m.call_no_catch(); }} catch (e) {{ passthrough = e; }}
        assert(passthrough instanceof TypeError && passthrough.message === 'no catch', 'js exception passthrough');

        // Escaping panics don't leak shadow-stack frames, through exports,
        // closures, or the import round trip.
        const sp0 = m.sp_now();
        const leakyClosure = m.make_closure();
        for (let i = 0; i < 64; i++) {{
            try {{ m.sp_leak_panic(i); }} catch (e) {{ assert(e.name === 'PanicError', 'leak panic'); }}
            try {{ leakyClosure(0); }} catch (e) {{ assert(e.name === 'PanicError', 'leak closure panic'); }}
            m.stack_closure_roundtrip();
        }}
        assert(m.sp_now() === sp0, `shadow stack drifted by ${{m.sp_now() - sp0}}`);

        // Class methods go through the same guard.
        const c = new m.Counter(41);
        assert(c.incr() === 42, 'Counter.incr');

        // A panicking method: PanicError, and the object is still usable.
        assert(c.incr() === 43, 'Counter.incr odd');
        let methodErr;
        try {{ c.panic_if_odd(); }} catch (e) {{ methodErr = e; }}
        assert(methodErr && methodErr.name === 'PanicError' && methodErr.message === 'odd: 43', `method panic ${{methodErr}}`);
        assert(c.incr() === 44, 'object usable after method panic');
        c.panic_if_odd();

        // An owned Closure called from JS: PanicError, and the closure is
        // still callable.
        const closure = m.make_closure();
        assert(closure(21) === 42, 'closure call');
        let closureErr;
        try {{ closure(0); }} catch (e) {{ closureErr = e; }}
        assert(closureErr && closureErr.name === 'PanicError' && closureErr.message === 'closure boom', `closure panic ${{closureErr}}`);
        assert(closure(4) === 8, 'closure usable after panic');

        // export -> import -> `&mut dyn FnMut`: the panic surfaces to the JS
        // caller of the closure as a PanicError and the export returns
        // normally with what JS observed.
        const rt = m.stack_closure_roundtrip();
        assert(rt.first === 6, `stack closure first call ${{rt.first}}`);
        assert(rt.second === 'PanicError: stack closure boom', `stack closure second call ${{rt.second}}`);

        // A panicking async export rejects with PanicError.
        assert(await m.async_maybe_panic(1) === 2, 'async export');
        let asyncErr;
        try {{ await m.async_maybe_panic(0); }} catch (e) {{ asyncErr = e; }}
        assert(asyncErr && asyncErr.name === 'PanicError' && asyncErr.message === 'async boom', `async panic ${{asyncErr}}`);
        assert(await m.async_maybe_panic(2) === 3, 'async usable after panic');

        // Exceptions from imports that aren't wasm-bindgen's (here an
        // Emscripten library function) aren't traps, so they reach the
        // caller untouched rather than aborting.
        let foreign;
        try {{ m.call_emscripten_throw(); }} catch (e) {{ foreign = e; }}
        assert(foreign === 'from emscripten', `foreign throw ${{foreign}}`);
        assert(aborts.length === 0, 'foreign throw does not abort');
        assert(m.maybe_panic(1) === 2, 'usable after foreign throw');

        // Likewise Emscripten's control-flow exceptions: `exit()` throws an
        // ExitStatus which reaches the caller rather than aborting.
        let exit;
        try {{ m.call_exit(3); }} catch (e) {{ exit = e; }}
        assert(exit && exit.name === 'ExitStatus' && exit.status === 3, `exit status ${{exit}}`);
        assert(aborts.length === 0, 'exit does not abort');
        // Emscripten's node shell records the status on the process as a
        // side effect of exit(); undo that so this script's own exit code
        // reflects the assertions.
        assert(process.exitCode === 3, `process.exitCode ${{process.exitCode}}`);
        process.exitCode = 0;

        // `set_on_abort` is driven by Emscripten's abort(): the glue wraps
        // the embedder's Module.onAbort (passed to Module() above) so the
        // Rust handler runs first and the embedder's still runs.
        let hookCalls = 0;
        globalThis.rustAbortHook = () => {{
            hookCalls++;
            assert(aborts.length === 0, 'rust abort hook runs before the embedder onAbort');
        }};
        assert(m.install_abort_hook() === true, 'set_on_abort returns None the first time');
        assert(m.install_abort_hook() === false, 'set_on_abort returns the previous handler');

        // `std::process::abort()` reaches Emscripten's abort() through libc,
        // which runs Module.onAbort, sets ABORT and re-traps; the trap that
        // comes back out through the export must not be aborted a second
        // time, so onAbort (and the Rust hook) fire exactly once.
        let abortErr;
        try {{ m.call_abort(); }} catch (e) {{ abortErr = e; }}
        assert(abortErr instanceof WebAssembly.RuntimeError, `abort surfaces as RuntimeError, got ${{abortErr}}`);
        assert(aborts.length === 1, `onAbort calls after abort(): ${{aborts.length}}`);
        assert(typeof aborts[0] === 'string', `onAbort got libc abort's message, not the re-trap: ${{aborts[0]}}`);
        assert(hookCalls === 1, `rust abort hook calls after abort(): ${{hookCalls}}`);

        // ABORT is now set, so later traps won't call onAbort again; each
        // of the following runs against a fresh instance.

        // A trap is handed to Emscripten's abort(): the embedder's onAbort
        // sees the original RuntimeError, abort() re-traps through the
        // module's `__trap` export (a real trap, which no wasm `catch_all`
        // on the way out can swallow) so the caller gets a RuntimeError, and
        // the Rust hook fires once along the way.
        {{
            const trapAborts = [];
            const m2 = await Module({{ printErr() {{}}, onAbort(what) {{ trapAborts.push(what); }} }});
            hookCalls = 0;
            globalThis.rustAbortHook = () => {{ hookCalls++; }};
            m2.install_abort_hook();
            let trap;
            try {{ m2.trap(); }} catch (e) {{ trap = e; }}
            assert(trap instanceof WebAssembly.RuntimeError, `abort surfaces as RuntimeError, got ${{trap}}`);
            assert(hookCalls === 1, `rust abort hook calls after trap: ${{hookCalls}}`);
            assert(trapAborts.length === 1, `onAbort calls after trap: ${{trapAborts.length}}`);
            assert(trapAborts[0] instanceof WebAssembly.RuntimeError && /unreachable/.test(trapAborts[0].message), `onAbort gets the trap, got ${{trapAborts[0]}}`);
            assert(aborts.length === 1, 'embedder onAbort of the first instance untouched');
        }}

        // With no embedder onAbort the glue installs one itself.
        {{
            const m3 = await Module({{ printErr() {{}} }});
            hookCalls = 0;
            m3.install_abort_hook();
            try {{ m3.trap(); }} catch (_) {{}}
            assert(hookCalls === 1, `rust abort hook calls without embedder onAbort: ${{hookCalls}}`);
        }}

        // A handler that aborts must not recurse: abort() runs onAbort
        // before setting ABORT, so without a re-entry guard the chain
        // abort -> onAbort -> handler -> abort -> ... would overflow the
        // stack and run the embedder's onAbort once per level.
        {{
            const nestedAborts = [];
            const m4 = await Module({{ printErr() {{}}, onAbort(what) {{ nestedAborts.push(what); }} }});
            hookCalls = 0;
            m4.install_aborting_abort_hook();
            let err;
            try {{ m4.trap(); }} catch (e) {{ err = e; }}
            assert(err instanceof WebAssembly.RuntimeError, `aborting handler surfaces as RuntimeError, got ${{err}}`);
            assert(hookCalls === 1, `aborting handler ran ${{hookCalls}} times`);
            assert(nestedAborts.length === 1, `onAbort calls with an aborting handler: ${{nestedAborts.length}}`);
        }}

        // A JS exception unwinding through a tokio event loop tick aborts:
        // tokio's task harness drops the future without completing the
        // task, so the loop would otherwise lose it silently.
        {{
            const m3 = await Module({{ printErr() {{}}, onAbort(what) {{ aborts.push(what); }} }});
            aborts.length = 0;
            let err;
            try {{ await m3.tokio_throws_in_first_poll(); }} catch (e) {{ err = e; }}
            assert(err instanceof WebAssembly.RuntimeError, `a throw in the first poll aborts, got ${{err}}`);
            assert(aborts.length === 1, `onAbort calls for the first poll: ${{aborts.length}}`);

            const m4 = await Module({{ printErr() {{}}, onAbort(what) {{ aborts.push(what); }} }});
            aborts.length = 0;
            const uncaught = new Promise((resolve) => process.once('uncaughtException', resolve));
            m4.tokio_throws_in_host_tick();
            err = await uncaught;
            assert(err instanceof WebAssembly.RuntimeError, `a throw in a host tick aborts, got ${{err}}`);
            assert(aborts.length === 1, `onAbort calls for the host tick: ${{aborts.length}}`);
            // Emscripten fails the process for an exception out of a callback.
            assert(process.exitCode === 1, `exit code after the abort: ${{process.exitCode}}`);
            process.exitCode = 0;
        }}

        console.log('ok');
        "#
        ),
    )
    .unwrap();

    Command::new("node")
        .arg("run.mjs")
        .current_dir(&out_dir)
        .assert()
        .success()
        .stdout(str::contains("main ran"))
        .stdout(str::contains("ok\n"));
}

/// JSPI on emscripten through its lifecycle hooks, built as a user would with
/// `--cfg wasm_bindgen_unstable_jspi` and `-sJSPI -sJSPI_HOOKS`. Needs an
/// emcc carrying the hooks (`<emscripten/jspi.h>`), a `wasm-opt` with the
/// `--jspi-hooks` pass, and a JSPI-capable node; skipped otherwise (CI
/// overlays the emscripten patchset for it). `-sREENTRANT_JSPI` implies the
/// hooks and gives every activation its own shadow stack, so the same program
/// also runs with interleaved suspensions under it.
#[test]
fn emscripten_end_to_end_jspi() {
    emscripten_jspi_end_to_end("emscripten_end_to_end_jspi", false);
}

#[test]
fn emscripten_end_to_end_reentrant_jspi() {
    emscripten_jspi_end_to_end("emscripten_end_to_end_reentrant_jspi", true);
}

fn emscripten_jspi_end_to_end(name: &str, reentrant: bool) {
    let Some(emcc) = which("emcc") else {
        eprintln!("skipping {name}: `emcc` not found on PATH");
        return;
    };
    let emcc = fs::canonicalize(&emcc).unwrap();
    if !emcc
        .parent()
        .unwrap()
        .join("system/include/emscripten/jspi.h")
        .is_file()
    {
        skip_jspi(
            name,
            "`emcc` has no JSPI lifecycle hooks (emscripten#27698)",
        );
        return;
    }
    let Some(node_flags) = node_jspi_flags() else {
        skip_jspi(name, "the `node` on PATH lacks JSPI (needs Node >= 24)");
        return;
    };

    let mut project = Project::new(name);
    project.target("wasm32-unknown-emscripten");
    project
        .file(
            "Cargo.toml",
            &format!(
                r#"
                [package]
                name = "{name}"
                version = "0.0.0"
                edition = "2021"

                [dependencies]
                wasm-bindgen = {{ path = "{root}" }}
                wasm-bindgen-futures = {{ path = "{root}/crates/futures" }}
                js-sys = {{ path = "{root}/crates/js-sys" }}

                [workspace]
                "#,
                root = REPO_ROOT.display(),
            ),
        )
        .file(
            ".cargo/config.toml",
            r#"
            [target.wasm32-unknown-emscripten]
            rustflags = [
              "-Cpanic=abort",
              "-Cllvm-args=-enable-emscripten-cxx-exceptions=0",
              "-Crelocation-model=static",
              "--cfg=wasm_bindgen_unstable_jspi",
              "-Clink-arg=-sWASM_BINDGEN",
              "-Clink-arg=-Wno-experimental",
              "-Clink-arg=-sJSPI",
              "-Clink-arg=-sJSPI_HOOKS",
              "-Clink-arg=-sMODULARIZE",
              "-Clink-arg=-sEXPORT_ES6",
            ]
            "#,
        )
        .file(
            "src/main.rs",
            r#"
            #![allow(deprecated)]
            use wasm_bindgen::prelude::*;

            #[wasm_bindgen]
            extern "C" {
                #[wasm_bindgen(suspending)]
                fn sleep_ms(ms: u32) -> u32;
                #[wasm_bindgen(catch, suspending)]
                fn settle(value: u32, reject: bool) -> Result<u32, JsValue>;
                fn note(value: u32);
            }

            // A sync export that parks mid-frame on a suspending import.
            #[wasm_bindgen(jspi)]
            pub fn sleep_then(ms: u32, value: u32) -> u32 {
                sleep_ms(ms) + value
            }

            // The rejection-to-data protocol of a `catch` suspending import.
            #[wasm_bindgen(jspi)]
            pub fn try_settle(value: u32, reject: bool) -> u32 {
                match settle(value, reject) {
                    Ok(v) => v,
                    Err(e) => e.as_f64().unwrap() as u32 + 1000,
                }
            }

            // Suspending on an arbitrary promise from sync code.
            #[wasm_bindgen(jspi)]
            pub fn block_on(p: js_sys::Promise) -> u32 {
                js_sys::futures::jspi_block_on_promise(&p).unwrap().as_f64().unwrap() as u32
            }

            // Context inheritance: a plain `spawn_local` from a jspi export
            // is promising-entered, so its poll may suspend on sync calls.
            #[wasm_bindgen(jspi)]
            pub fn spawn_suspending(ms: u32, value: u32) {
                wasm_bindgen_futures::spawn_local(async move {
                    note(sleep_ms(ms) + value);
                });
            }

            fn main() {
                println!("main ran");
            }
            "#,
        );
    if reentrant {
        // Implies `-sJSPI_HOOKS`; passed alongside the config's flags.
        project.cargo_cmd.env("EMCC_CFLAGS", "-sREENTRANT_JSPI");
    }

    let cli_dir = Path::new(env!("CARGO_BIN_EXE_wasm-bindgen"))
        .parent()
        .unwrap();
    let path = env::join_paths(
        std::iter::once(cli_dir.to_path_buf())
            .chain(env::split_paths(&env::var_os("PATH").unwrap_or_default())),
    )
    .unwrap();
    project.cargo_cmd.env("PATH", path);

    let wasm = project.build();
    let js = wasm.with_extension("js");
    let out_dir = project.root.join("pkg");
    fs::create_dir_all(&out_dir).unwrap();
    fs::copy(&js, out_dir.join(format!("{name}.js"))).unwrap();
    fs::copy(&wasm, out_dir.join(format!("{name}.wasm"))).unwrap();
    fs::write(out_dir.join("package.json"), r#"{ "type": "module" }"#).unwrap();
    fs::write(
        out_dir.join("run.mjs"),
        format!(
            r#"
        const assert = (c, msg) => {{ if (!c) throw new Error('assertion failed: ' + msg); }};
        const notes = [];
        globalThis.sleep_ms = ms => new Promise(r => setTimeout(() => r(ms), ms));
        globalThis.settle = (value, reject) =>
            reject ? Promise.reject(value) : Promise.resolve(value);
        globalThis.note = v => notes.push(v);

        const {{ default: Module }} = await import('./{name}.js');
        const m = await Module();

        // A sync jspi export returns a promise and really waited.
        const t0 = Date.now();
        const slept = m.sleep_then(30, 1);
        assert(slept instanceof Promise, 'jspi export returns a Promise');
        assert(await slept === 31, 'sleep_then');
        assert(Date.now() - t0 >= 25, 'sleep_then waited');

        // Under -sREENTRANT_JSPI several fibers may be parked at once.
        if ({reentrant}) {{
            const many = await Promise.all([m.sleep_then(20, 1), m.sleep_then(5, 2), m.sleep_then(10, 3)]);
            assert(many.join() === '21,7,13', `interleaved ${{many}}`);
        }}

        assert(await m.try_settle(7, false) === 7, 'catch suspending fulfilled');
        assert(await m.try_settle(7, true) === 1007, 'catch suspending rejected as data');
        assert(await m.block_on(Promise.resolve(41)) === 41, 'jspi_block_on_promise');

        // The spawned task suspends on its own fiber after the export returned.
        await m.spawn_suspending(10, 100);
        assert(notes.length === 0, 'spawned task has not run yet');
        await new Promise(r => setTimeout(r, 60));
        assert(notes.join() === '110', `spawn_local inherited the JSPI context: ${{notes}}`);

        console.log('ok');
        "#
        ),
    )
    .unwrap();

    Command::new("node")
        .args(node_flags)
        .arg("run.mjs")
        .current_dir(&out_dir)
        .assert()
        .success()
        .stdout(str::contains("main ran"))
        .stdout(str::contains("ok\n"));
}

/// `#[wasm_bindgen(jspi, experimental_tokio)]`: a promising export that runs
/// its future to completion with `block_on` on a tokio runtime which parks by
/// JSPI suspension of the activation, whether the park is tokio's own or a
/// suspension issued from task code. The runtime stays entered while parked,
/// so the invocations run one at a time. Built with
/// `-sJSPI -sREENTRANT_JSPI`.
#[test]
fn emscripten_end_to_end_jspi_tokio() {
    let Some((out_dir, node_flags)) =
        emscripten_jspi_tokio_project("emscripten_end_to_end_jspi_tokio")
    else {
        return;
    };
    Command::new("node")
        .args(node_flags)
        .arg("run.mjs")
        .current_dir(&out_dir)
        .assert()
        .success()
        .stdout(str::contains("main ran"))
        .stdout(str::contains("ok\n"));
}

/// Builds the `jspi, experimental_tokio` program and its `run.mjs`; `None`
/// when the toolchain lacks the JSPI hooks or a JSPI-capable node.
fn emscripten_jspi_tokio_project(name: &str) -> Option<(PathBuf, &'static [&'static str])> {
    let Some(emcc) = which("emcc") else {
        eprintln!("skipping {name}: `emcc` not found on PATH");
        return None;
    };
    let emcc = fs::canonicalize(&emcc).unwrap();
    if !emcc
        .parent()
        .unwrap()
        .join("system/include/emscripten/jspi.h")
        .is_file()
    {
        skip_jspi(
            name,
            "`emcc` has no JSPI lifecycle hooks (emscripten#27698)",
        );
        return None;
    }
    let Some(node_flags) = node_jspi_flags() else {
        skip_jspi(name, "the `node` on PATH lacks JSPI (needs Node >= 24)");
        return None;
    };

    let mut project = Project::new(name);
    project.target("wasm32-unknown-emscripten");
    project
        .file(
            "Cargo.toml",
            &format!(
                r#"
                [package]
                name = "{name}"
                version = "0.0.0"
                edition = "2021"

                [dependencies]
                wasm-bindgen = {{ path = "{root}" }}
                wasm-bindgen-futures = {{ path = "{root}/crates/futures" }}
                js-sys = {{ path = "{root}/crates/js-sys" }}
                tokio = {{ version = "1.55", default-features = false, features = ["rt", "time"] }}

                [workspace]
                "#,
                root = REPO_ROOT.display(),
            ),
        )
        .file(
            ".cargo/config.toml",
            r#"
            [target.wasm32-unknown-emscripten]
            rustflags = [
              "-Cpanic=abort",
              "-Cllvm-args=-enable-emscripten-cxx-exceptions=0",
              "-Crelocation-model=static",
              "--cfg=wasm_bindgen_unstable_jspi",
              "--cfg=wasm_bindgen_unstable_tokio",
              "--cfg=tokio_unstable",
              "-Clink-arg=-sWASM_BINDGEN",
              "-Clink-arg=-Wno-experimental",
              "-Clink-arg=-sERROR_ON_UNDEFINED_SYMBOLS=0",
              "-Clink-arg=-sJSPI",
              "-Clink-arg=-sREENTRANT_JSPI",
              "-Clink-arg=-sMODULARIZE",
              "-Clink-arg=-sEXPORT_ES6",
            ]
            "#,
        )
        .file(
            "src/main.rs",
            r#"
            #![allow(deprecated)]
            use wasm_bindgen::prelude::*;
            use std::time::Duration;

            #[wasm_bindgen]
            extern "C" {
                #[wasm_bindgen(suspending)]
                fn sleep_ms(ms: u32) -> u32;
            }

            // (a) tokio waits park the activation; a spawned task is joined.
            #[wasm_bindgen(jspi, experimental_tokio)]
            pub async fn sleep_and_spawn(ms: u32) -> u32 {
                tokio::time::sleep(Duration::from_millis(ms as u64)).await;
                tokio::spawn(async move { ms + 1 }).await.unwrap()
            }

            // (b) each invocation owns its runtime and parks independently.
            #[wasm_bindgen(jspi, experimental_tokio = "isolated")]
            pub async fn isolated_sleep(ms: u32) -> u32 {
                tokio::time::sleep(Duration::from_millis(ms as u64)).await;
                ms
            }

            // (c) a JSPI suspension issued directly by the root.
            #[wasm_bindgen(jspi, experimental_tokio)]
            pub async fn block_on_promise(p: js_sys::Promise) -> u32 {
                let v = js_sys::futures::jspi_block_on_promise(&p).unwrap().as_f64().unwrap() as u32;
                tokio::time::sleep(Duration::from_millis(1)).await;
                v + 2
            }

            // (d) a suspension issued from task code rather than by tokio.
            #[wasm_bindgen(jspi, experimental_tokio)]
            pub async fn task_suspends(ms: u32) -> u32 {
                tokio::spawn(async move { sleep_ms(ms) }).await.unwrap() + 3
            }

            #[wasm_bindgen(jspi, experimental_tokio = "isolated")]
            pub async fn isolated_task_suspends(ms: u32) -> u32 {
                tokio::spawn(async move { sleep_ms(ms) }).await.unwrap() + 4
            }

            // (e) an event loop export, called while a `block_on` is parked.
            #[wasm_bindgen(experimental_tokio)]
            pub async fn hosted_sleep(ms: u32) -> u32 {
                tokio::time::sleep(Duration::from_millis(ms as u64)).await;
                ms + 5
            }

            fn main() {
                println!("main ran");
            }
            "#,
        );

    let cli_dir = Path::new(env!("CARGO_BIN_EXE_wasm-bindgen"))
        .parent()
        .unwrap();
    let path = env::join_paths(
        std::iter::once(cli_dir.to_path_buf())
            .chain(env::split_paths(&env::var_os("PATH").unwrap_or_default())),
    )
    .unwrap();
    project.cargo_cmd.env("PATH", path);

    let wasm = project.build();
    let js = wasm.with_extension("js");
    // To JS these are sync jspi exports: promising-entered, so the runtime's
    // parks suspend the activation, and awaited to the value.
    let glue = fs::read_to_string(&js).unwrap();
    for export in ["sleep_and_spawn", "isolated_sleep"] {
        assert!(
            glue.contains(&format!("WebAssembly.promising(wasmExports[\"{export}\"])")),
            "{export} should be entered through WebAssembly.promising"
        );
    }
    let out_dir = project.root.join("pkg");
    fs::create_dir_all(&out_dir).unwrap();
    fs::copy(&js, out_dir.join(format!("{name}.js"))).unwrap();
    fs::copy(&wasm, out_dir.join(format!("{name}.wasm"))).unwrap();
    fs::write(out_dir.join("package.json"), r#"{ "type": "module" }"#).unwrap();
    fs::write(
        out_dir.join("run.mjs"),
        format!(
            r#"
        const assert = (c, msg) => {{ if (!c) throw new Error('assertion failed: ' + msg); }};
        globalThis.sleep_ms = ms => new Promise(r => setTimeout(() => r(ms), ms));
        const {{ default: Module }} = await import('./{name}.js');
        const m = await Module();

        let t0 = Date.now();
        const a = m.sleep_and_spawn(20);
        assert(a instanceof Promise, 'a jspi export returns a Promise');
        assert(await a === 21, 'sleep_and_spawn');
        assert(Date.now() - t0 >= 15, 'the tokio timer waited');

        assert(await m.isolated_sleep(10) === 10, 'isolated_sleep');
        assert(await m.block_on_promise(Promise.resolve(40)) === 42, 'jspi_block_on_promise in the root');
        assert(await m.task_suspends(5) === 8, 'a suspension inside task code');
        assert(await m.isolated_task_suspends(5) === 9, 'a suspension inside an isolated task');

        // An event loop cannot tick while a `block_on` is parked on the
        // thread: its ticks wait for the `block_on` to return.
        {{
            const order = [];
            const settle = (name, p) => p.then((v) => {{ order.push(name); return v; }});
            const parked = settle('parked', m.sleep_and_spawn(30));
            const hosted = settle('hosted', m.hosted_sleep(1));
            assert((await Promise.all([parked, hosted])).join() === '31,6', 'parked and hosted results');
            assert(order.join() === 'parked,hosted', `hosted ticks wait for the park: ${{order}}`);
            assert(await m.hosted_sleep(1) === 6, 'the event loop ticks again afterwards');
        }}

        console.log('ok');
        "#
        ),
    )
    .unwrap();
    Some((out_dir, node_flags))
}

#[test]
fn emscripten_user_imports_are_prefixed() {
    // User module imports land in the `--extern-pre-js` sidecar at module top
    // level alongside emcc's runtime, and the imported names come verbatim from
    // the user's JS. They're prefixed with `__wbg_` so arbitrary names (e.g. a
    // function literally called `Module`) can't collide with emcc globals. The
    // public export (`run`) stays unprefixed.
    let mut project = Project::new("emscripten_user_imports_are_prefixed");
    project.file(
        "src/lib.rs",
        r#"
            use wasm_bindgen::prelude::*;

            // A name that would collide with emscripten's runtime if unprefixed.
            #[wasm_bindgen(module = "imports")]
            extern "C" {
                fn Module() -> i32;
            }

            #[wasm_bindgen(inline_js = "export function snippet_value() { return 7; }")]
            extern "C" {
                fn snippet_value() -> i32;
            }

            #[wasm_bindgen]
            pub fn run() -> i32 {
                Module() + snippet_value()
            }
        "#,
    );

    let built = project.build();
    let mut module = ModuleConfig::new().parse_file(&built).unwrap();
    module.customs.add(RawCustomSection {
        name: "__wasm_bindgen_emscripten_marker".into(),
        data: vec![1],
    });
    let emscripten_wasm = project.root.join("emscripten_input.wasm");
    module.emit_wasm_file(&emscripten_wasm).unwrap();

    let out_dir = project.root.join("pkg-emscripten");
    fs::create_dir_all(&out_dir).unwrap();
    wasm_bindgen_cli::wasm_bindgen::run_cli_with_args([
        "wasm-bindgen".as_ref(),
        "--out-dir".as_ref(),
        out_dir.as_os_str(),
        emscripten_wasm.as_os_str(),
    ])
    .unwrap();

    // ESM imports live in the extern-pre sidecar, aliased to a `__wbg_` local.
    let extern_pre = fs::read_to_string(out_dir.join("library_bindgen.extern-pre.js")).unwrap();
    assert!(
        extern_pre.contains("Module as __wbg_Module"),
        "module import should be aliased to a __wbg_-prefixed local:\n{extern_pre}"
    );
    assert!(
        extern_pre.contains("snippet_value as __wbg_snippet_value"),
        "inline-js snippet import should be aliased to a __wbg_-prefixed local:\n{extern_pre}"
    );
    // The bare user name must NOT bind at module scope (no collision with emcc).
    assert!(
        !extern_pre.contains("import { Module }")
            && !extern_pre.contains("import { Module,")
            && !extern_pre.contains(", Module }"),
        "the unprefixed `Module` must not be imported into module scope:\n{extern_pre}"
    );

    // The library shims reference the prefixed locals.
    let lib = fs::read_to_string(out_dir.join("library_bindgen.js")).unwrap();
    assert!(
        lib.contains("__wbg_Module(") && lib.contains("__wbg_snippet_value("),
        "shims should call the prefixed import locals:\n{lib}"
    );
    // The public export keeps its clean name.
    assert!(
        lib.contains("$run: function run("),
        "the public export `run` must stay unprefixed:\n{lib}"
    );
}

#[test]
fn emscripten_end_to_end_panic_abort_js_exception_aborts() {
    if !require_emcc("emscripten_end_to_end_panic_abort_js_exception_aborts") {
        return;
    }

    let mut project = Project::new("emscripten_end_to_end_panic_abort_js_exception_aborts");
    project.target("wasm32-unknown-emscripten");
    project
        .file(
            "Cargo.toml",
            &format!(
                r#"
                [package]
                name = "emscripten_end_to_end_panic_abort_js_exception_aborts"
                version = "0.0.0"
                edition = "2021"

                [dependencies]
                wasm-bindgen = {{ path = "{root}" }}

                [workspace]
                "#,
                root = REPO_ROOT.display(),
            ),
        )
        .file(
            ".cargo/config.toml",
            r#"
            [target.wasm32-unknown-emscripten]
            rustflags = [
              "-Cpanic=abort",
              "-Cllvm-args=-enable-emscripten-cxx-exceptions=0",
              "-Crelocation-model=static",
              "-Clink-arg=-sWASM_BINDGEN",
              "-Clink-arg=-sMODULARIZE",
              "-Clink-arg=-sEXPORT_ES6",
            ]
            "#,
        )
        .file(
            "src/main.rs",
            r#"
            use wasm_bindgen::prelude::*;

            #[wasm_bindgen]
            extern "C" {
                #[wasm_bindgen(js_name = "jsThrows")]
                fn js_throws(); // no `catch`
                #[wasm_bindgen(js_name = "jsOnAbort")]
                fn js_on_abort();
            }

            #[wasm_bindgen]
            pub fn do_the_thing() {
                js_throws();
            }

            #[wasm_bindgen]
            pub fn exit_now() {
                std::process::exit(3);
            }

            fn on_abort() {
                js_on_abort();
            }

            pub fn main() {
                wasm_bindgen::handler::set_on_abort(on_abort);
            }
            "#,
        );

    // emcc resolves `wasm-bindgen` from PATH: put this workspace's CLI first.
    project.cargo_cmd.env("PATH", path_with_workspace_cli());

    let wasm = project.build();
    let js = wasm.with_extension("js");
    assert!(
        js.is_file(),
        "emcc should emit {} next to the wasm",
        js.display()
    );

    let out_dir = project.root.join("pkg");
    fs::create_dir_all(&out_dir).unwrap();
    fs::copy(
        &js,
        out_dir.join("emscripten_end_to_end_panic_abort_js_exception_aborts.js"),
    )
    .unwrap();
    fs::copy(
        &wasm,
        out_dir.join("emscripten_end_to_end_panic_abort_js_exception_aborts.wasm"),
    )
    .unwrap();
    fs::write(out_dir.join("package.json"), r#"{ "type": "module" }"#).unwrap();
    fs::write(
        out_dir.join("run.mjs"),
        r#"
        import Module from './emscripten_end_to_end_panic_abort_js_exception_aborts.js';
        const mode = process.argv[2];
        const original = new Error("oops!");
        let m, abortCause, handlerCalls = 0;
        globalThis.jsOnAbort = () => { handlerCalls++; };
        globalThis.jsThrows = () => {
            // Emscripten's control flow exceptions are not errors.
            if (mode === 'exit') m.exit_now();
            if (mode === 'unwind') throw 'unwind';
            throw original;
        };
        m = await Module({
            onAbort(what) {
                abortCause = what;
            }
        });
        // Emscripten's abort() runs onAbort and then traps, so the call
        // itself always throws.
        let err;
        try { m.do_the_thing(); } catch (e) { err = e; }
        console.log("threw RuntimeError", err instanceof WebAssembly.RuntimeError);
        console.log("threw ExitStatus", err?.name === 'ExitStatus' && err.status === 3);
        console.log("threw unwind", err === 'unwind');
        console.log("onAbort got original", abortCause === original);
        console.log("set_on_abort calls", handlerCalls);
        // exit() sets the exit code.
        process.exitCode = 0;
        "#,
    )
    .unwrap();

    for (mode, threw, aborted) in [
        ("throw", "threw RuntimeError true", true),
        ("exit", "threw ExitStatus true", false),
        ("unwind", "threw unwind true", false),
    ] {
        Command::new("node")
            .arg("run.mjs")
            .arg(mode)
            .current_dir(&out_dir)
            .assert()
            .success()
            .stdout(str::contains(threw))
            .stdout(str::contains(format!("onAbort got original {aborted}")))
            .stdout(str::contains(format!(
                "set_on_abort calls {}",
                u32::from(aborted)
            )));
    }
}

#[test]
fn generated_paths_survive_shadowed_core_alloc_std() {
    let mut project = Project::new("generated_paths_survive_shadowed_core_alloc_std");
    project.dep("wasm-bindgen-futures = { path = '{root}/crates/futures' }");
    project.file(
        "src/lib.rs",
        r#"
            use wasm_bindgen::prelude::*;

            // User items shadowing the crate names the expansion relies on. In
            // 2018+ a `mod core` in scope wins over the extern-prelude `core`,
            // so any unqualified `core::`/`alloc::`/`std::` path in generated
            // code resolves in here and fails to compile.
            mod core { pub mod mem {} pub mod option {} pub mod borrow {} pub mod marker {} }
            mod alloc { pub mod vec {} }
            mod std { pub mod vec {} }

            // Imported type: exercises the phantom-data, `to_js` and
            // `RefFromWasmAbi` (`ManuallyDrop`) shapes.
            #[wasm_bindgen]
            extern "C" {
                type Widget;
                #[wasm_bindgen(constructor)]
                fn new() -> Widget;
                #[wasm_bindgen(method)]
                fn tap(this: &Widget);

                // `slice_to_array` names `alloc::vec::Vec` in the describe type
                // and `core::option::Option` in the ABI conversion.
                #[wasm_bindgen(slice_to_array)]
                fn take_slice(xs: &[u32]);
                #[wasm_bindgen(slice_to_array)]
                fn take_opt_slice(xs: Option<&[u32]>);
            }

            // Exported fn taking `&T` in an `async` body: exercises the
            // `borrow::Borrow` anchor shape.
            #[wasm_bindgen]
            pub struct Held { pub v: u32 }

            #[wasm_bindgen]
            pub async fn hold(h: &Held) -> u32 { h.v }

            #[wasm_bindgen]
            pub fn go() {
                let w = Widget::new();
                w.tap();
                take_slice(&[1u32, 2]);
                take_opt_slice(None);
                take_opt_slice(Some(&[3u32]));
            }
        "#,
    );

    // A successful `cargo build` is the assertion.
    project.build();
}

/// `slice_to_array` only changes codegen for *imported* (`extern "C"`)
/// function arguments; on exported free functions and `#[wasm_bindgen]`
/// impl-block methods it is documented as a no-op, since there's no
/// outgoing-argument conversion for those to redirect. In particular, the
/// compile-time rejection of `slice_to_array` on a `&mut [T]` argument (it
/// would silently discard JS's writes, since an owned `Array` has nowhere to
/// write them back to) must not fire here: on an export, the argument is a
/// completely ordinary `&mut [T]` all along -- JS gets the usual writable
/// typed-array view, so there's nothing to warn about, and the attribute
/// being present at all is a copy/paste artifact rather than user intent.
#[test]
fn slice_to_array_is_a_no_op_on_exported_mut_slice_args() {
    let mut project = Project::new("slice_to_array_is_a_no_op_on_exported_mut_slice_args");
    project.file(
        "src/lib.rs",
        r#"
            use wasm_bindgen::prelude::*;

            #[wasm_bindgen]
            pub fn bump(#[wasm_bindgen(slice_to_array)] xs: &mut [u8]) {
                for x in xs {
                    *x += 1;
                }
            }

            #[wasm_bindgen]
            pub struct Doubler;

            #[wasm_bindgen]
            impl Doubler {
                #[wasm_bindgen(constructor)]
                pub fn new() -> Doubler {
                    Doubler
                }

                pub fn double(&self, #[wasm_bindgen(slice_to_array)] xs: &mut [u16]) {
                    for x in xs {
                        *x *= 2;
                    }
                }
            }
        "#,
    );

    // A successful `cargo build` is the assertion: `slice_to_array` on these
    // `&mut` arguments must stay inert rather than tripping the import-only
    // rejection.
    project.build();
}

/// `slice_to_array` used to name `::std::vec::Vec` in the type it describes
/// through. `::std::` is an absolute path to the `std` *crate*, so unlike the
/// shadowing cases above this was not a hygiene problem -- it simply does not
/// resolve in a `#![no_std]` crate, which `wasm-bindgen` explicitly supports.
/// The generated code now goes through the `alloc` re-export instead.
#[test]
fn slice_to_array_works_in_a_no_std_crate() {
    let mut project = Project::new("slice_to_array_works_in_a_no_std_crate");
    // Written out rather than going through `dep`, because the point of the test
    // is `default-features = false` and `Project` seeds a plain `wasm-bindgen`
    // dependency that would collide with a second entry for the same key.
    project.file(
        "Cargo.toml",
        &format!(
            "
            [package]
            name = 'slice_to_array_works_in_a_no_std_crate'
            version = '1.0.0'
            edition = '2021'

            [dependencies]
            wasm-bindgen = {{ path = '{root}', default-features = false }}

            [lib]
            crate-type = ['cdylib']

            [workspace]

            [profile.dev]
            codegen-units = 1
        ",
            root = REPO_ROOT.display(),
        ),
    );
    project.file(
        "src/lib.rs",
        r#"
            #![no_std]

            extern crate alloc;

            use wasm_bindgen::prelude::*;

            // Minimum viable `no_std` scaffolding. Nothing here is exercised --
            // the crate only has to *link* for the test to mean anything.
            #[panic_handler]
            fn panic(_: &core::panic::PanicInfo) -> ! {
                core::arch::wasm32::unreachable()
            }

            struct Bump;
            unsafe impl core::alloc::GlobalAlloc for Bump {
                unsafe fn alloc(&self, _: core::alloc::Layout) -> *mut u8 {
                    core::ptr::null_mut()
                }
                unsafe fn dealloc(&self, _: *mut u8, _: core::alloc::Layout) {}
            }
            #[global_allocator]
            static ALLOC: Bump = Bump;

            #[wasm_bindgen]
            extern "C" {
                #[wasm_bindgen(slice_to_array)]
                fn take_slice(xs: &[u32]);
                #[wasm_bindgen(slice_to_array)]
                fn take_opt_slice(xs: Option<&[u32]>);
            }

            #[wasm_bindgen]
            pub fn go() {
                take_slice(&[1u32, 2]);
                take_opt_slice(None);
                take_opt_slice(Some(&[3u32]));
            }
        "#,
    );

    // A successful `cargo build` is the assertion.
    project.build();
}

#[test]
fn split_debug_info() {
    /// Collect the name and data of each custom section in a Wasm module.
    fn custom_sections(wasm: &[u8]) -> Vec<(String, Vec<u8>)> {
        wasmparser::Parser::new(0)
            .parse_all(wasm)
            .filter_map(|payload| match payload.unwrap() {
                Payload::CustomSection(s) => Some((s.name().to_string(), s.data().to_vec())),
                _ => None,
            })
            .collect()
    }

    /// Get the contents of the code section of a Wasm module.
    fn code_section(wasm: &[u8]) -> Vec<u8> {
        wasmparser::Parser::new(0)
            .parse_all(wasm)
            .find_map(|payload| match payload.unwrap() {
                Payload::CodeSectionStart { range, .. } => Some(wasm[range].to_vec()),
                _ => None,
            })
            .expect("no code section")
    }

    /// Encode a string as a Wasm name string: a LEB128 length, then the
    /// UTF-8 bytes.
    fn name_string(s: &str) -> Vec<u8> {
        assert!(s.len() < 128);
        let mut bytes = vec![s.len() as u8];
        bytes.extend_from_slice(s.as_bytes());
        bytes
    }

    /// Get the data of the `external_debug_info` custom section, if the
    /// module has one.
    fn external_debug_info(wasm: &[u8]) -> Option<Vec<u8>> {
        let sections = custom_sections(wasm)
            .into_iter()
            .filter(|(name, _)| name == "external_debug_info")
            .collect::<Vec<_>>();
        assert!(sections.len() <= 1);
        sections.into_iter().next().map(|(_, data)| data)
    }

    let mut project = Project::new("split_debug_info");
    project.file(
        "src/lib.rs",
        r#"
            use wasm_bindgen::prelude::*;

            #[wasm_bindgen]
            pub fn add(a: u32, b: u32) -> u32 {
                a + b
            }
        "#,
    );

    // `--split-debug-info` writes the debug info to a second file and
    // records that file's name in the main module by default.
    let out_dir = project
        .wasm_bindgen("--target web --split-debug-info")
        .unwrap();
    let main = fs::read(out_dir.join("split_debug_info_bg.wasm")).unwrap();
    let debug = fs::read(out_dir.join("split_debug_info_bg.debug.wasm")).unwrap();
    wasmparser::validate(&main).unwrap();

    let main_sections = custom_sections(&main);
    assert!(
        main_sections
            .iter()
            .all(|(name, _)| !name.starts_with(".debug_")),
        "main module must not contain DWARF sections"
    );
    assert_eq!(
        external_debug_info(&main),
        Some(name_string("split_debug_info_bg.debug.wasm"))
    );

    // The debug file keeps the DWARF sections and the code section, and
    // does not point at itself.
    assert_eq!(external_debug_info(&debug), None);
    assert_eq!(code_section(&main), code_section(&debug));

    // `--debug-info-url` changes the recorded URL, not the file name.
    let url = "http://localhost:5173/app_bg.debug.wasm";
    let out_dir = project
        .wasm_bindgen(&format!(
            "--target web --split-debug-info --debug-info-url {url}"
        ))
        .unwrap();
    let main = fs::read(out_dir.join("split_debug_info_bg.wasm")).unwrap();
    assert!(out_dir.join("split_debug_info_bg.debug.wasm").is_file());
    assert_eq!(external_debug_info(&main), Some(name_string(url)));

    // `--debug-info-url` requires `--split-debug-info`.
    assert!(project
        .wasm_bindgen("--target web --debug-info-url http://localhost/app.wasm")
        .is_err());

    // Without `--split-debug-info`, the DWARF stays embedded and no debug
    // file or `external_debug_info` section appears.
    let out_dir = project.wasm_bindgen("--target web --keep-debug").unwrap();
    let main = fs::read(out_dir.join("split_debug_info_bg.wasm")).unwrap();
    assert!(!out_dir.join("split_debug_info_bg.debug.wasm").exists());
    assert_eq!(external_debug_info(&main), None);
}

#[test]
fn source_map() {
    /// Get the data of each custom section called `name` in a Wasm module.
    fn custom_sections(wasm: &[u8], name: &str) -> Vec<Vec<u8>> {
        wasmparser::Parser::new(0)
            .parse_all(wasm)
            .filter_map(|payload| match payload.unwrap() {
                Payload::CustomSection(s) if s.name() == name => Some(s.data().to_vec()),
                _ => None,
            })
            .collect()
    }

    fn has_dwarf(wasm: &[u8]) -> bool {
        wasmparser::Parser::new(0).parse_all(wasm).any(|payload| {
            matches!(payload.unwrap(), Payload::CustomSection(s) if s.name().starts_with(".debug_"))
        })
    }

    /// Get the range of the code section of a Wasm module, and its contents.
    fn code_section(wasm: &[u8]) -> (std::ops::Range<usize>, Vec<u8>) {
        wasmparser::Parser::new(0)
            .parse_all(wasm)
            .find_map(|payload| match payload.unwrap() {
                Payload::CodeSectionStart { range, .. } => {
                    Some((range.clone(), wasm[range].to_vec()))
                }
                _ => None,
            })
            .expect("no code section")
    }

    fn name_string(s: &str) -> Vec<u8> {
        assert!(s.len() < 128);
        let mut bytes = vec![s.len() as u8];
        bytes.extend_from_slice(s.as_bytes());
        bytes
    }

    /// Decode the call sites in the `ranges` of a Wasm source map: the
    /// source index and 0-based line and column of each.
    fn call_sites(map: &serde_json::Value) -> Vec<(usize, u64, u64)> {
        let mut out = Vec::new();
        for range in map["ranges"].as_array().unwrap() {
            for item in range.as_str().unwrap().split(',') {
                let Some(item) = item.strip_prefix('I') else {
                    continue;
                };
                let (mut values, mut value, mut shift) = (Vec::new(), 0u64, 0);
                for c in item.bytes() {
                    let digit = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
                        .iter()
                        .position(|&b| b == c)
                        .unwrap() as u64;
                    value |= (digit & 31) << shift;
                    shift += 5;
                    if digit & 32 == 0 {
                        values.push(value);
                        (value, shift) = (0, 0);
                    }
                }
                out.push((values[0] as usize, values[1], values[2]));
            }
        }
        out
    }

    /// Decode the names of the variables (`D` items) in a source's scopes:
    /// signed name indices, each relative to the previous variable's.
    fn variable_names(scopes: &str, names: &[serde_json::Value]) -> Vec<String> {
        let (mut out, mut index) = (Vec::new(), 0i64);
        for item in scopes.split(',') {
            let Some(item) = item.strip_prefix('D') else {
                continue;
            };
            let (mut value, mut shift) = (0i64, 0);
            for c in item.bytes() {
                let digit = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
                    .iter()
                    .position(|&b| b == c)
                    .unwrap() as i64;
                value |= (digit & 31) << shift;
                shift += 5;
                if digit & 32 == 0 {
                    index += if value & 1 == 1 {
                        -(value >> 1)
                    } else {
                        value >> 1
                    };
                    out.push(names[index as usize].as_str().unwrap().to_string());
                    (value, shift) = (0, 0);
                }
            }
        }
        out
    }

    /// Decode the mappings of a Wasm source map into module offsets and, for
    /// each, the source index and 0-based line it maps to, if any.
    fn mappings(map: &serde_json::Value) -> Vec<(u64, Option<(usize, u64)>)> {
        let mut fields = [0i64; 4];
        let mut out = Vec::new();
        for segment in map["mappings"].as_str().unwrap().split(',') {
            let (mut values, mut value, mut shift) = (Vec::new(), 0i64, 0);
            for c in segment.bytes() {
                let digit = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
                    .iter()
                    .position(|&b| b == c)
                    .unwrap() as i64;
                value |= (digit & 31) << shift;
                shift += 5;
                if digit & 32 == 0 {
                    values.push(if value & 1 == 1 {
                        -(value >> 1)
                    } else {
                        value >> 1
                    });
                    (value, shift) = (0, 0);
                }
            }
            for (field, delta) in fields.iter_mut().zip(&values) {
                *field += delta;
            }
            let location = (values.len() >= 4).then(|| (fields[1] as usize, fields[2] as u64));
            out.push((fields[0] as u64, location));
        }
        out
    }

    let lib = r#"
            use wasm_bindgen::prelude::*;

            #[inline(always)]
            fn double(a: u32) -> u32 {
                a.wrapping_mul(2)
            }

            #[wasm_bindgen]
            pub fn add(a: u32, b: u32) -> u32 {
                double(a).wrapping_add(b)
            }
        "#;
    let line = |text: &str| lib.lines().position(|line| line.contains(text)).unwrap() as u64;
    let mut project = Project::new("source_map");
    project.file("src/lib.rs", lib);

    // `--source-map` writes the map beside the module, records its name in
    // the module, and leaves the DWARF out.
    let out_dir = project.wasm_bindgen("--target web --source-map").unwrap();
    let main = fs::read(out_dir.join("source_map_bg.wasm")).unwrap();
    wasmparser::validate(&main).unwrap();
    assert!(
        !has_dwarf(&main),
        "main module must not contain DWARF sections"
    );
    assert_eq!(
        custom_sections(&main, "sourceMappingURL"),
        [name_string("source_map_bg.wasm.map")]
    );
    let map: serde_json::Value =
        serde_json::from_slice(&fs::read(out_dir.join("source_map_bg.wasm.map")).unwrap()).unwrap();
    assert_eq!(map["version"], 3);

    // Every mapping is in the code section or at its end, and some code maps
    // to the line that declares `add`.
    let (code, _) = code_section(&main);
    let sources = map["sources"].as_array().unwrap();
    let lib_rs = sources
        .iter()
        .position(|source| source.as_str().unwrap().ends_with("src/lib.rs"))
        .expect("`src/lib.rs` is a source");
    let mappings = mappings(&map);
    assert!(mappings
        .iter()
        .all(|&(offset, _)| (code.start..=code.end).contains(&(offset as usize))));
    assert!(mappings
        .iter()
        .any(|&(_, location)| location == Some((lib_rs, line("pub fn add")))));

    // The scopes name both functions, and `add`'s range has the call of
    // `double` inlined into it, at `double(a)` in `add`.
    let names = map["names"].as_array().unwrap();
    for name in ["source_map::add", "source_map::double"] {
        assert!(names.iter().any(|n| n == name), "{name} in {names:?}");
    }
    assert!(map["scopes"][lib_rs].is_string());
    let column = |text: &str| lib.lines().find_map(|l| l.find(text)).unwrap() as u64;
    let calls: Vec<_> = call_sites(&map)
        .into_iter()
        .filter_map(|(source, line, column)| (source == lib_rs).then_some((line, column)))
        .collect();
    let call = (line("double(a)"), column("double(a)"));
    assert!(calls.contains(&call), "{call:?} in {calls:?}");

    // Without `--source-map-variables`, the scopes list no variables (`D`
    // items) and the ranges bind none (`G` items).
    let items = |s: &serde_json::Value| -> Vec<char> {
        s.as_str()
            .unwrap()
            .split(',')
            .filter_map(|item| item.chars().next())
            .collect()
    };
    let has_variables = |map: &serde_json::Value| {
        let scopes = map["scopes"].as_array().unwrap();
        let ranges = map["ranges"].as_array().unwrap();
        scopes
            .iter()
            .filter(|s| s.is_string())
            .any(|s| items(s).contains(&'D'))
            || ranges.iter().any(|r| items(r).contains(&'G'))
    };
    assert!(!has_variables(&map));

    // With it, from the dev profile's full DWARF, the scopes list `add`'s `a`
    // and `b`, and the ranges bind them to expressions that read them in a
    // paused frame. The module is the same either way.
    let out_dir = project
        .wasm_bindgen("--target web --source-map --source-map-variables")
        .unwrap();
    let with_variables = fs::read(out_dir.join("source_map_bg.wasm")).unwrap();
    assert_eq!(code_section(&main).1, code_section(&with_variables).1);
    let map: serde_json::Value =
        serde_json::from_slice(&fs::read(out_dir.join("source_map_bg.wasm.map")).unwrap()).unwrap();
    assert!(has_variables(&map));
    let lib_rs = map["sources"]
        .as_array()
        .unwrap()
        .iter()
        .position(|source| source.as_str().unwrap().ends_with("src/lib.rs"))
        .expect("`src/lib.rs` is a source");
    let names = map["names"].as_array().unwrap();
    let variables = variable_names(map["scopes"][lib_rs].as_str().unwrap(), names);
    for name in ["a", "b"] {
        assert!(
            variables.iter().any(|v| v == name),
            "{name} in {variables:?}"
        );
    }
    assert!(names
        .iter()
        .any(|n| n.as_str().unwrap().contains("locals[")));

    // `--source-map-variables` requires `--source-map`.
    assert!(project
        .wasm_bindgen("--target web --source-map-variables")
        .is_err());

    // The map describes the same code as the module built with the DWARF.
    let out_dir = project.wasm_bindgen("--target web --keep-debug").unwrap();
    let with_dwarf = fs::read(out_dir.join("source_map_bg.wasm")).unwrap();
    assert_eq!(code_section(&main).1, code_section(&with_dwarf).1);

    // With `--keep-debug`, the module keeps its DWARF as well.
    let out_dir = project
        .wasm_bindgen("--target web --source-map --keep-debug")
        .unwrap();
    let main = fs::read(out_dir.join("source_map_bg.wasm")).unwrap();
    assert!(has_dwarf(&main));
    assert!(out_dir.join("source_map_bg.wasm.map").is_file());
    assert_eq!(custom_sections(&main, "sourceMappingURL").len(), 1);

    // With `--split-debug-info`, the module points at both files.
    let out_dir = project
        .wasm_bindgen("--target web --source-map --split-debug-info")
        .unwrap();
    let main = fs::read(out_dir.join("source_map_bg.wasm")).unwrap();
    assert!(!has_dwarf(&main));
    assert!(has_dwarf(
        &fs::read(out_dir.join("source_map_bg.debug.wasm")).unwrap()
    ));
    assert_eq!(
        custom_sections(&main, "external_debug_info"),
        [name_string("source_map_bg.debug.wasm")]
    );
    assert_eq!(
        custom_sections(&main, "sourceMappingURL"),
        [name_string("source_map_bg.wasm.map")]
    );

    // `--source-map-url` changes the recorded URL, not the file name.
    let url = "http://localhost:5173/app_bg.wasm.map";
    let out_dir = project
        .wasm_bindgen(&format!("--target web --source-map --source-map-url {url}"))
        .unwrap();
    let main = fs::read(out_dir.join("source_map_bg.wasm")).unwrap();
    assert!(out_dir.join("source_map_bg.wasm.map").is_file());
    assert_eq!(
        custom_sections(&main, "sourceMappingURL"),
        [name_string(url)]
    );

    // `--source-map-url` requires `--source-map`.
    assert!(project
        .wasm_bindgen("--target web --source-map-url http://localhost/app.wasm.map")
        .is_err());

    // Without DWARF, the map is still written, with no mappings.
    let mut module = ModuleConfig::new().parse_file(project.build()).unwrap();
    let no_dwarf = project.root.join("no_dwarf.wasm");
    module.emit_wasm_file(&no_dwarf).unwrap();
    let out_dir = run_wasm_bindgen(
        &no_dwarf,
        &project.root.join("pkg-no-dwarf"),
        "--target web --source-map",
    )
    .unwrap();
    let main = fs::read(out_dir.join("no_dwarf_bg.wasm")).unwrap();
    assert_eq!(
        custom_sections(&main, "sourceMappingURL"),
        [name_string("no_dwarf_bg.wasm.map")]
    );
    let map: serde_json::Value =
        serde_json::from_slice(&fs::read(out_dir.join("no_dwarf_bg.wasm.map")).unwrap()).unwrap();
    assert_eq!(map["mappings"], "");
}

/// Look up an executable on `PATH`. Used so the test can opportunistically
/// validate the generated .d.ts with `tsc` without hard-requiring it.
fn which(name: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    for dir in env::split_paths(&path) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

// ─── JSPI (JS Promise Integration) runtime tests ─────────────────────────────
//
// These build a JSPI module and run it under a JSPI-capable Node
// (Node ≥ 24; CI's `test_native` job pins 24.15). They exercise the interaction
// between JSPI stack switching and the in-wasm exception-handling / abort-handler
// machinery, which is reasoned about statically elsewhere but only proven here.

/// Shared library for the JSPI runtime tests. Mirrors the `jspi` example but
/// trimmed to the functions the Node harness drives directly.
const JSPI_LIB_RS: &str = r#"
    #![allow(deprecated)]
    use wasm_bindgen::prelude::*;
    use js_sys::Promise;
    use js_sys::futures::jspi_block_on_promise as block_on_promise;

    #[wasm_bindgen(inline_js = "
        export function note_drop() { globalThis.__jspi_drops = (globalThis.__jspi_drops | 0) + 1; }
        export function note_spawn(v) { (globalThis.__jspi_spawns ??= []).push(v); }
    ")]
    extern "C" {
        fn note_drop();
        fn note_spawn(v: u32);
    }

    // Increments a JS-side counter when dropped, so tests can prove destructors
    // run on a resumed-then-unwound fiber stack.
    struct DropGuard;
    impl Drop for DropGuard {
        fn drop(&mut self) { note_drop(); }
    }

    #[no_mangle]
    pub static mut __abort_called: u32 = 0;

    fn on_abort() { unsafe { __abort_called = 1; } }

    #[wasm_bindgen]
    pub fn setup_abort_handler() -> bool {
        wasm_bindgen::handler::set_on_abort(on_abort).is_none()
    }

    #[wasm_bindgen]
    pub fn simple_add(a: u32, b: u32) -> u32 { a + b }

    // Plain (NON-jspi) export that calls a suspending import with no
    // `WebAssembly.promising` frame on the stack — fails with `SuspendError`
    // at the import boundary.
    #[wasm_bindgen]
    pub fn misuse_suspend() {
        let p = Promise::resolve(&JsValue::UNDEFINED);
        let _ = block_on_promise(&p);
    }

    // Happy path: suspend on an already-resolved promise, then resume.
    // Returns 42.
    #[wasm_bindgen(jspi)]
    pub fn do_sleep() -> u32 {
        let p = Promise::resolve(&JsValue::from(41u32));
        let v = block_on_promise(&p).unwrap_throw();
        v.as_f64().unwrap_or(0.0) as u32 + 1
    }

    // Deep recursion, suspend at the bottom, then allocate a `Vec` at every
    // level on the way back up. `deep_alloc(N) == 1000 + N*(N+1)/2`, so
    // `deep_alloc(20) == 1210`. Run concurrently this also proves per-fiber
    // shadow-stack isolation.
    #[wasm_bindgen(jspi)]
    pub fn deep_alloc(depth: u32) -> u32 { deep_alloc_inner(depth) }

    #[inline(never)]
    fn deep_alloc_inner(depth: u32) -> u32 {
        let buf = [depth as u8; 1024];
        let _ = core::hint::black_box(&buf);
        if depth == 0 {
            let p = Promise::resolve(&JsValue::UNDEFINED);
            block_on_promise(&p).unwrap_throw();
            let v: Vec<u32> = vec![1000];
            v[0]
        } else {
            let child = deep_alloc_inner(depth - 1);
            let v: Vec<u32> = vec![depth];
            child + v[0]
        }
    }

    // Panic AFTER a suspend/resume, with a `DropGuard` live across the suspend.
    // Exercises unwind starting from a post-switch native stack with the shadow
    // stack freshly restored by the in-wasm suspending wrapper.
    #[wasm_bindgen(jspi)]
    pub fn panic_after_resume() {
        let _g = DropGuard;
        let p = Promise::resolve(&JsValue::UNDEFINED);
        block_on_promise(&p).unwrap_throw();
        panic!("boom after resume");
    }

    // A rejected non-`catch` suspending import: the exception unwinds through
    // Rust frames — running destructors under panic=unwind — and rejects the
    // promising call's promise with the original reason.
    #[wasm_bindgen(jspi)]
    pub fn reject_no_catch() -> u32 {
        let _g = DropGuard;
        always_rejects()
    }

    // The async-form analog: the rejection unwinds out of a
    // promising-entered poll; the trampoline's dropped promise surfaces it
    // as an unhandled rejection and the task is abandoned.
    #[wasm_bindgen(jspi)]
    pub async fn async_reject_no_catch() -> u32 {
        let _g = DropGuard;
        always_rejects()
    }

    // The async-form analog of `panic_after_resume`: a panic in a poll after
    // a suspend/resume, with a `DropGuard` live across the suspension.
    #[wasm_bindgen(jspi)]
    pub async fn async_panic_after_resume() {
        let _g = DropGuard;
        let p = Promise::resolve(&JsValue::UNDEFINED);
        block_on_promise(&p).unwrap_throw();
        panic!("boom in poll");
    }

    // Rejection path: the suspend wrapper catches the JSTag exception thrown
    // at the resume point and reports it as `Err` data via the
    // `__wbindgen_jspi_rejected` flag. Returns the rejection reason (13).
    #[wasm_bindgen(jspi)]
    pub fn check_rejection() -> u32 {
        let p = Promise::reject(&JsValue::from(13u32));
        match block_on_promise(&p) {
            Err(v) => v.as_f64().unwrap_or(0.0) as u32,
            Ok(_) => 0,
        }
    }

    #[wasm_bindgen(inline_js = "
        export function get_text() { return new Promise(r => setTimeout(() => r('hello world'), 1)); }
        export function flaky(ok) { return ok ? Promise.resolve(41) : Promise.reject(new Error('nope')); }
        export function throws_sync() { throw new Error('sync boom'); }
        export function plain_throw(msg) { throw new Error(msg); }
        export function plain_ok(v) { return v + 1; }
        export function always_rejects() { return Promise.reject(new Error('nocatch nope')); }
    ")]
    extern "C" {
        // Non-externref return: marshalled to String in Rust post-resume.
        #[wasm_bindgen(suspending)]
        fn get_text() -> String;
        // catch + suspending: rejections surface as `Err` data.
        #[wasm_bindgen(catch, suspending)]
        fn flaky(ok: bool) -> Result<u32, JsValue>;
        // A synchronous throw is converted to a rejection by the Suspending
        // shim, so it ticks and surfaces as `Err` like a rejection.
        #[wasm_bindgen(catch, suspending)]
        fn throws_sync() -> Result<u32, JsValue>;
        // Plain (non-suspending) `catch` imports: the ordinary exception
        // machinery (handleError, or wasm catch wrappers under the abort
        // handler), exercised under fibers.
        #[wasm_bindgen(catch)]
        fn plain_throw(msg: &str) -> Result<u32, JsValue>;
        #[wasm_bindgen(catch)]
        fn plain_ok(v: u32) -> Result<u32, JsValue>;
        // Non-`catch` suspending import whose promise always rejects: the
        // JSTag exception is rethrown at the resume point (over a restored
        // shadow stack) and unwinds through the Rust frames.
        #[wasm_bindgen(suspending)]
        fn always_rejects() -> u32;
    }

    #[wasm_bindgen(jspi)]
    pub fn fetch_text_len() -> u32 {
        get_text().len() as u32
    }

    #[wasm_bindgen(jspi)]
    pub fn try_flaky(ok: bool) -> u32 {
        match flaky(ok) {
            Ok(v) => v + 1,
            Err(_) => 13,
        }
    }

    #[wasm_bindgen(jspi)]
    pub fn try_sync_throw() -> u32 {
        match throws_sync() {
            Ok(v) => v,
            Err(_) => 27,
        }
    }

    // Plain-`catch` (non-suspending) imports under a fiber: the exception
    // machinery must work both before and after a suspension.
    #[wasm_bindgen(jspi)]
    pub fn catch_plain_around_suspend() -> u32 {
        let a = match plain_throw("before suspend") {
            Err(_) => 1,
            Ok(_) => 0,
        };
        let p = Promise::resolve(&JsValue::UNDEFINED);
        block_on_promise(&p).unwrap_throw();
        let b = match plain_throw("after suspend") {
            Err(_) => 2,
            Ok(_) => 0,
        };
        a + b + plain_ok(1).unwrap_throw()
    }

    // jspi methods on exported classes emit `async` class methods.
    #[wasm_bindgen]
    pub struct Counter {
        n: u32,
    }

    #[wasm_bindgen]
    impl Counter {
        #[wasm_bindgen(constructor)]
        pub fn new(n: u32) -> Counter {
            Counter { n }
        }

        #[wasm_bindgen(jspi)]
        pub fn add_slept(&self, v: u32) -> u32 {
            let p = Promise::resolve(&JsValue::from(v));
            let got = block_on_promise(&p).unwrap_throw();
            self.n + got.as_f64().unwrap_or(0.0) as u32
        }
    }

    // A Result-returning jspi export: `Err` is thrown at the JS boundary
    // inside the async glue wrapper, rejecting the returned Promise.
    #[wasm_bindgen(jspi)]
    pub fn fallible_fiber(ok: bool) -> Result<u32, JsValue> {
        let p = Promise::resolve(&JsValue::UNDEFINED);
        block_on_promise(&p).unwrap_throw();
        if ok {
            Ok(7)
        } else {
            Err(JsValue::from_str("fiber says no"))
        }
    }

    // A future that wakes itself synchronously *during* poll (exercising the
    // pre-created resolver) and returns Pending a few times before resolving.
    struct SelfWaking { remaining: u32 }
    impl core::future::Future for SelfWaking {
        type Output = u32;
        fn poll(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
        ) -> core::task::Poll<u32> {
            if self.remaining == 0 {
                core::task::Poll::Ready(7)
            } else {
                self.remaining -= 1;
                cx.waker().wake_by_ref();
                core::task::Poll::Pending
            }
        }
    }

    // A Rust future awaited from sync jspi code: scheduled on the ordinary
    // microtask executor via `future_to_promise`, with the fiber suspending
    // on the completion promise.
    #[wasm_bindgen(jspi)]
    pub fn drive_future() -> u32 {
        let promise = wasm_bindgen_futures::future_to_promise(async {
            Ok(JsValue::from(SelfWaking { remaining: 3 }.await))
        });
        block_on_promise(&promise).unwrap().as_f64().unwrap() as u32
    }

    // Sync helper that suspends: only callable where the poll runs on a
    // fiber — i.e. from a task spawned within a JSPI context.
    fn sync_add_one(p: &js_sys::Promise) -> u32 {
        block_on_promise(p).unwrap().as_f64().unwrap() as u32 + 1
    }

    // Context inheritance: a *plain* `spawn_local` from inside a jspi
    // export spawns a promising-entered task, whose poll may park
    // mid-frame on a suspending sync call until `gate` settles.
    #[wasm_bindgen(jspi)]
    pub fn spawn_suspending(gate: js_sys::Promise) {
        wasm_bindgen_futures::spawn_local(async move {
            note_spawn(sync_add_one(&gate));
        });
    }

    // Transitive inheritance: a task spawned from a promising-entered
    // poll is itself promising-entered, two levels deep.
    #[wasm_bindgen(jspi)]
    pub fn spawn_nested(gate: js_sys::Promise) {
        wasm_bindgen_futures::spawn_local(async move {
            wasm_bindgen_futures::spawn_local(async move {
                note_spawn(sync_add_one(&gate) + 100);
            });
        });
    }

    // A jspi async export: the same JS contract as a plain async export
    // (the caller receives a Promise), but the body's polls are
    // promising-entered, so sync callees may suspend mid-poll.
    #[wasm_bindgen(jspi)]
    pub async fn async_mixed(a: js_sys::Promise, gate: js_sys::Promise) -> u32 {
        let x = js_sys::futures::JsFuture::from(a).await.unwrap()
            .as_f64().unwrap() as u32;
        x + sync_add_one(&gate)
    }

    // The same `catch` matrix inside a promising-entered poll: a suspending
    // import's rejection and a plain-catch throw both surface as `Err` data
    // mid-poll.
    #[wasm_bindgen(jspi)]
    pub async fn async_try_flaky(ok: bool) -> u32 {
        let plain = match plain_throw("in poll") {
            Err(_) => 100,
            Ok(_) => 0,
        };
        plain + match flaky(ok) {
            Ok(v) => v + 1,
            Err(_) => 13,
        }
    }

    // `Err` from a jspi async export rejects the returned promise, through
    // the internal promising `future_to_promise` reject path.
    #[wasm_bindgen(jspi)]
    pub async fn async_fallible(ok: bool) -> Result<u32, JsValue> {
        let p = Promise::resolve(&JsValue::UNDEFINED);
        block_on_promise(&p).unwrap_throw();
        if ok {
            Ok(9)
        } else {
            Err(JsValue::from_str("async fiber says no"))
        }
    }

    // An ordinary `spawn_local` future on the plain microtask executor:
    // `steps` awaits (one queue poll each), then invokes `done`. Its
    // progress while jspi tasks sit suspended is the proof that a
    // suspended poll parks only its own task, not the executor.
    #[wasm_bindgen]
    pub fn spawn_ordinary(steps: u32, done: js_sys::Function) {
        wasm_bindgen_futures::spawn_local(async move {
            for i in 0..steps {
                let p = js_sys::Promise::resolve(&JsValue::from(i));
                js_sys::futures::JsFuture::from(p).await.unwrap();
                note_spawn(1000 + i);
            }
            done.call0(&JsValue::NULL).unwrap();
        });
    }

    // Returns the address of a shadow-stack local, approximating the empty-
    // stack SP. Used to detect shadow-stack leaks across fiber completions.
    #[wasm_bindgen]
    pub fn sp_probe() -> u32 {
        let buf = [0u8; 16];
        core::hint::black_box(&buf) as *const _ as u32
    }

    // Plain sync export holding a live 4 KiB shadow-stack frame while calling
    // back into JS, so a promising export started by `f` enters with a shadow-
    // stack offset below the true stack top. When that fiber suspends, this
    // frame unwinds; on the fiber's completion the SP must be reset to the
    // stack top, not the entry offset, or the 4 KiB is leaked forever.
    #[wasm_bindgen]
    pub fn call_nested(f: &js_sys::Function) {
        let buf = [0u8; 4096];
        let _ = core::hint::black_box(&buf);
        f.call0(&JsValue::NULL).unwrap_throw();
        let _ = core::hint::black_box(&buf);
    }
"#;

/// Returns the node flags under which the `node` on `PATH` exposes JSPI
/// (`WebAssembly.Suspending`): none on Node 25+ (JSPI on by default; newer
/// Node removes the flag entirely), `--experimental-wasm-jspi` on Node 24.
/// `None` (skip) on older Node, which either rejects the flag (≤ 20) or
/// lacks the API (22).
/// Skips an emscripten JSPI test for a toolchain reason, or fails when CI
/// asserts the toolchain is present (`WASM_BINDGEN_REQUIRE_EMSCRIPTEN_JSPI`).
fn skip_jspi(name: &str, reason: &str) {
    if env::var_os("WASM_BINDGEN_REQUIRE_EMSCRIPTEN_JSPI").is_some() {
        panic!("{name}: {reason}, but WASM_BINDGEN_REQUIRE_EMSCRIPTEN_JSPI is set");
    }
    eprintln!("skipping {name}: {reason}");
}

fn node_jspi_flags() -> Option<&'static [&'static str]> {
    const PROBE: &str = "process.exit(typeof WebAssembly.Suspending === 'function' ? 0 : 1)";
    const FLAGGED: &[&str] = &["--experimental-wasm-jspi"];
    for flags in [&[] as &[&str], FLAGGED] {
        let supported = std::process::Command::new("node")
            .args(flags)
            .args(["-e", PROBE])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        if supported {
            return Some(flags);
        }
    }
    None
}

/// Builds the JSPI test project, writes a `node:test` harness wrapping
/// `describe_body`, and asserts it passes under a JSPI-capable `node`.
/// Each test must pass a unique `name`. Pass `panic_unwind` to build with
/// nightly `-Cpanic=unwind -Zbuild-std`, which emits modern EH instructions.
fn run_jspi_test(
    name: &str,
    lib_rs: &str,
    wasm_bindgen_args: &str,
    panic_unwind: bool,
    describe_body: &str,
) {
    let Some(node_flags) = node_jspi_flags() else {
        skip_jspi(name, "the `node` on PATH lacks JSPI (needs Node >= 24)");
        return;
    };

    let mut project = Project::new(name);
    project.file("src/lib.rs", lib_rs).file(
        "Cargo.toml",
        &format!(
            "
                [package]
                name = \"{name}\"
                authors = []
                version = \"1.0.0\"
                edition = '2021'

                [dependencies]
                wasm-bindgen = {{ path = '{repo}' }}
                js-sys = {{ path = '{repo}/crates/js-sys' }}
                # Async jspi exports expand to the internal executor via the
                # `wasm_bindgen_futures` path, like all async exports.
                wasm-bindgen-futures = {{ path = '{repo}/crates/futures' }}

                [lib]
                crate-type = ['cdylib']

                [workspace]

                [profile.dev]
                codegen-units = 1
            ",
            name = name,
            repo = REPO_ROOT.display(),
        ),
    );

    if panic_unwind {
        project
            .cargo_cmd
            .env("RUSTUP_TOOLCHAIN", "nightly")
            .env("RUSTFLAGS", "-Cpanic=unwind")
            .arg("-Zbuild-std=std,panic_unwind");
    }

    let out_dir = project.wasm_bindgen(wasm_bindgen_args).unwrap();

    let preamble = format!(
        r#"
const {{ describe, it }} = require('node:test');
const assert = require('node:assert/strict');

// Capture the wasm exports before the generated JS module hides them, so the
// abort/termination flags can be read straight out of linear memory.
let wasmExports = null;
const OrigInstance = WebAssembly.Instance;
WebAssembly.Instance = function(module, imports) {{
    const instance = new OrigInstance(module, imports);
    wasmExports = instance.exports;
    return instance;
}};
const wasm = require('./{name}.js');
WebAssembly.Instance = OrigInstance;

function abortCalled() {{
    const addr = wasmExports.__abort_called.value;
    return new Int32Array(wasmExports.memory.buffer)[addr / 4] !== 0;
}}
function isTerminated() {{
    const addr = wasmExports.__instance_terminated.value;
    return new Int32Array(wasmExports.memory.buffer)[addr / 4] !== 0;
}}
"#
    );
    fs::write(
        out_dir.join("test_jspi.js"),
        format!("{preamble}{describe_body}"),
    )
    .unwrap();

    Command::new("node")
        .args(node_flags)
        .arg("--test")
        .arg("test_jspi.js")
        .current_dir(&out_dir)
        .assert()
        .success();
}

#[test]
fn jspi_runtime_basics() {
    run_jspi_test(
        "jspi_runtime_basics",
        JSPI_LIB_RS,
        "--target nodejs",
        false,
        r#"
describe('jspi runtime', () => {
    it('suspends on a resolved promise and resumes', async () => {
        assert.strictEqual(await wasm.do_sleep(), 42);
    });

    it('restores the shadow SP across deep recursion + post-resume alloc', async () => {
        assert.strictEqual(await wasm.deep_alloc(20), 1210);
    });

    it('keeps per-fiber shadow stacks isolated across concurrent fibers', async () => {
        const r = await Promise.all([wasm.deep_alloc(20), wasm.deep_alloc(20), wasm.deep_alloc(20)]);
        assert.deepStrictEqual(r, [1210, 1210, 1210]);
    });

    it('fails with SuspendError when no promising frame is on the stack', async () => {
        let threw = false;
        try { await wasm.misuse_suspend(); } catch (e) {
            threw = true;
            assert.match(String(e), /SuspendError|promising/);
        }
        assert.ok(threw, 'misuse_suspend should have thrown');
    });

    it('returns promise rejections as data', async () => {
        assert.strictEqual(await wasm.check_rejection(), 13);
    });

    it('marshals non-externref suspending returns post-resume', async () => {
        assert.strictEqual(await wasm.fetch_text_len(), 11);
    });

    it('catch + suspending surfaces fulfillment and rejection as Result', async () => {
        assert.strictEqual(await wasm.try_flaky(true), 42);
        assert.strictEqual(await wasm.try_flaky(false), 13);
    });

    it('catch + suspending converts synchronous throws into Err', async () => {
        assert.strictEqual(await wasm.try_sync_throw(), 27);
    });

    it('plain catch imports work before and after a suspension', async () => {
        assert.strictEqual(await wasm.catch_plain_around_suspend(), 5);
    });

    it('catch works for suspending and plain imports inside a promising-entered poll', async () => {
        assert.strictEqual(await wasm.async_try_flaky(true), 142);
        assert.strictEqual(await wasm.async_try_flaky(false), 113);
    });

    it('Result-returning jspi async exports reject the promise with Err', async () => {
        assert.strictEqual(await wasm.async_fallible(true), 9);
        await assert.rejects(() => wasm.async_fallible(false), /async fiber says no/);
    });

    it('supports jspi methods on classes', async () => {
        const c = new wasm.Counter(10);
        assert.strictEqual(await c.add_slept(5), 15);
    });

    it('Result-returning jspi exports reject the promise with Err', async () => {
        assert.strictEqual(await wasm.fallible_fiber(true), 7);
        await assert.rejects(() => wasm.fallible_fiber(false), /fiber says no/);
    });

    it('mixed fulfillment and rejection across concurrent fibers', async () => {
        const r = await Promise.all([
            wasm.try_flaky(true),
            wasm.check_rejection(),
            wasm.try_flaky(false),
            wasm.deep_alloc(20),
        ]);
        assert.deepStrictEqual(r, [42, 13, 13, 1210]);
    });

    it('awaits a Rust future from sync jspi code via future_to_promise', async () => {
        assert.strictEqual(await wasm.drive_future(), 7);
    });

    it('a jspi async export mixes .await with sync suspension', async () => {
        let resolveGate;
        const gate = new Promise(r => { resolveGate = r; });
        const p = wasm.async_mixed(Promise.resolve(30), gate);
        setTimeout(() => resolveGate(11), 0);
        assert.strictEqual(await p, 42);
    });

    it('context inheritance is transitive across nested spawns', async () => {
        globalThis.__jspi_spawns = [];
        let resolve3;
        const gate3 = new Promise(r => { resolve3 = r; });
        wasm.spawn_nested(gate3);
        setTimeout(() => resolve3(7), 0);
        await new Promise(r => setTimeout(r, 10));
        assert.deepStrictEqual(globalThis.__jspi_spawns, [108]);
    });

    it('suspended polls park only their task: the executor keeps polling', async () => {
        globalThis.__jspi_spawns = [];
        let resolve1, resolve2;
        const gate1 = new Promise(r => { resolve1 = r; });
        const gate2 = new Promise(r => { resolve2 = r; });
        // Two tasks REALLY suspended mid-poll, in parallel — spawned with
        // plain spawn_local from inside a jspi export (context inheritance).
        wasm.spawn_suspending(gate1);
        wasm.spawn_suspending(gate2);
        // An ordinary future on the plain executor whose multi-poll
        // progress is the ONLY thing that unblocks them — resolved out of
        // order. If a suspended poll stalled the executor, this deadlocks.
        wasm.spawn_ordinary(2, () => { resolve2(20); resolve1(10); });
        await new Promise(r => setTimeout(r, 0));
        assert.deepStrictEqual(globalThis.__jspi_spawns, [1000, 1001, 21, 11]);
    });

    it('resets the SP to the stack top when a fiber entered over live frames completes', async () => {
        const before = wasm.sp_probe();
        // Start a fiber from inside a sync export holding a live 4 KiB shadow
        // frame. The fiber suspends; call_nested's frame unwinds while it is
        // pending; on completion the SP must return to the true stack top.
        let pending;
        wasm.call_nested(() => { pending = wasm.do_sleep(); });
        assert.strictEqual(await pending, 42);
        assert.strictEqual(wasm.sp_probe(), before, 'shadow stack leaked across fiber completion');
    });
});
"#,
    );
}

#[test]
fn jspi_abort_handler_suspend_misuse() {
    run_jspi_test(
        "jspi_abort_handler_suspend_misuse",
        JSPI_LIB_RS,
        "--target nodejs --force-enable-abort-handler",
        false,
        r#"
describe('jspi misuse under --force-enable-abort-handler', () => {
    it('routes the import-boundary SuspendError through the abort handler', () => {
        assert.strictEqual(wasm.setup_abort_handler(), true);
        assert.strictEqual(abortCalled(), false);
        // The suspending import is wrapped in an `Aborting` try_table; calling
        // it without a promising frame throws SuspendError in-wasm, which the
        // wrapper routes to a clean abort via __wbindgen_rethrow_critical.
        assert.throws(() => wasm.misuse_suspend(), (e) => {
            assert.match(e.message, /Critical error/);
            return true;
        });
        assert.strictEqual(abortCalled(), true);
        assert.strictEqual(isTerminated(), true);
    });

    it('blocks all exports after termination', () => {
        assert.throws(() => wasm.simple_add(1, 2), /Module terminated/);
    });
});
"#,
    );
}

#[test]
fn jspi_abort_handler_happy_and_panic() {
    run_jspi_test(
        "jspi_abort_handler_happy_and_panic",
        JSPI_LIB_RS,
        "--target nodejs --force-enable-abort-handler",
        false,
        r#"
describe('jspi under --force-enable-abort-handler', () => {
    // Proves a try_table EH frame survives a JSPI stack switch on the happy
    // path: the catch-wrapper transform predates JSPI and wraps a call that
    // now suspends mid-flight.
    it('still suspends, resumes, and returns correct values with the handler armed', async () => {
        assert.strictEqual(wasm.setup_abort_handler(), true);
        assert.strictEqual(await wasm.do_sleep(), 42);
        const r = await Promise.all([wasm.deep_alloc(20), wasm.deep_alloc(20), wasm.deep_alloc(20)]);
        assert.deepStrictEqual(r, [1210, 1210, 1210]);
    });

    // Under the abort handler, plain catch imports take the wasm-catch-wrapper
    // path (rather than handleError); the wrapper's EH frame must behave across
    // the fiber's suspension.
    it('plain catch imports use wasm catch wrappers correctly under fibers', async () => {
        assert.strictEqual(await wasm.catch_plain_around_suspend(), 5);
        assert.strictEqual(await wasm.async_try_flaky(false), 113);
    });

    it('rejects (rather than hangs or corrupts) when a fiber panics after resume', async () => {
        await assert.rejects(() => wasm.panic_after_resume());
    });
});
"#,
    );
}

#[test]
fn jspi_panic_unwind() {
    run_jspi_test(
        "jspi_panic_unwind",
        JSPI_LIB_RS,
        "--target nodejs",
        true,
        r#"
describe('jspi with panic=unwind', () => {
    // Under panic=unwind the catch wrappers are generated with no flag, so every
    // suspending-import call is wrapped in an EH frame that is live across the
    // JSPI stack switch on the happy path.
    it('concurrent fibers suspend, resume, and return correct values', async () => {
        const r = await Promise.all([wasm.deep_alloc(20), wasm.deep_alloc(20), wasm.deep_alloc(20)]);
        assert.deepStrictEqual(r, [1210, 1210, 1210]);
    });

    it('panic after resume rejects and runs destructors across the suspend', async () => {
        globalThis.__jspi_drops = 0;
        await assert.rejects(() => wasm.panic_after_resume());
        assert.ok((globalThis.__jspi_drops | 0) >= 1, 'DropGuard must run on unwind');
    });

    it('fiber state stays clean after an unwound fiber', async () => {
        // The export wrapper's exceptional path must reset the fiber globals;
        // stale state would corrupt subsequent fibers or misroute the
        // suspending-import guard.
        await assert.rejects(() => wasm.panic_after_resume());
        assert.strictEqual(await wasm.deep_alloc(20), 1210);
        let threw = false;
        try { await wasm.misuse_suspend(); } catch (e) { threw = true; }
        assert.ok(threw, 'misuse_suspend should still throw after an unwound fiber');
    });

    it('a rejected non-catch suspending import unwinds destructors and rejects the promise', async () => {
        globalThis.__jspi_drops = 0;
        await assert.rejects(() => wasm.reject_no_catch(), /nocatch nope/);
        assert.ok((globalThis.__jspi_drops | 0) >= 1, 'DropGuard must run on foreign-exception unwind');
        assert.strictEqual(await wasm.deep_alloc(20), 1210);
    });

    it('catch still surfaces Err with unwind EH frames live, in fibers and polls', async () => {
        assert.strictEqual(await wasm.try_flaky(false), 13);
        assert.strictEqual(await wasm.async_try_flaky(false), 113);
    });

    // A spawned poll's promise is deliberately dropped, so an unwind out of
    // it is *specified* to surface as an unhandled rejection. Observe it
    // with the runner's own listeners parked, or node:test would attribute
    // the rejection to the running test and fail it.
    async function expectUnhandled(trigger) {
        const saved = process.rawListeners('unhandledRejection');
        process.removeAllListeners('unhandledRejection');
        try {
            const seen = new Promise(r => process.once('unhandledRejection', r));
            trigger();
            return await seen;
        } finally {
            for (const l of saved) process.on('unhandledRejection', l);
        }
    }

    it('a rejected non-catch suspending import mid-poll surfaces as an unhandled rejection', async () => {
        globalThis.__jspi_drops = 0;
        const err = await expectUnhandled(() => wasm.async_reject_no_catch());
        assert.match(String(err), /nocatch nope/);
        assert.ok((globalThis.__jspi_drops | 0) >= 1, 'DropGuard must run when the poll unwinds');
        // Only that task is abandoned: fibers and polls still work.
        assert.strictEqual(await wasm.async_try_flaky(true), 142);
    });

    it('a panic mid-poll after resume runs destructors and abandons only that task', async () => {
        globalThis.__jspi_drops = 0;
        await expectUnhandled(() => wasm.async_panic_after_resume());
        assert.ok((globalThis.__jspi_drops | 0) >= 1, 'DropGuard must run across the suspend on unwind');
        assert.strictEqual(await wasm.deep_alloc(20), 1210);
        assert.strictEqual(await wasm.async_fallible(true), 9);
    });
});
"#,
    );
}

#[test]
fn jspi_async_only_module() {
    // Regression test: a module whose ONLY jspi usage is `async fn` exports
    // must still keep the spawn machinery (the trampoline signal is "any
    // jspi export", sync or async — async jspi exports root the context for
    // their internal spawn, so stubbing the intrinsics would trap on the
    // first call).
    run_jspi_test(
        "jspi_async_only_module",
        r#"
    #![allow(deprecated)]
    use wasm_bindgen::prelude::*;
    use js_sys::futures::jspi_block_on_promise;

    fn sync_double(p: &js_sys::Promise) -> u32 {
        jspi_block_on_promise(p).unwrap().as_f64().unwrap() as u32 * 2
    }

    #[wasm_bindgen(jspi)]
    pub async fn async_double(p: js_sys::Promise) -> u32 {
        sync_double(&p)
    }
"#,
        "--target nodejs",
        false,
        r#"
describe('jspi async-only module', () => {
    it('an async jspi export roots the context for its own spawn', async () => {
        assert.strictEqual(await wasm.async_double(Promise.resolve(21)), 42);
    });
});
"#,
    );
}

#[test]
fn stripped_custom_section_errors_helpfully() {
    // Post-processing tools (e.g. `llvm-objcopy --strip-all`, which since
    // LLVM 23 removes all custom sections) can strip `__wasm_bindgen_unstable`
    // from a module before the CLI runs. The module still contains all the
    // wasm-bindgen shims, so this must produce an actionable error rather
    // than the confusing "import of `X` doesn't have an adapter listed".
    let mut project = Project::new("stripped_custom_section_errors_helpfully");
    project.file(
        "src/lib.rs",
        r#"
            use wasm_bindgen::prelude::*;

            #[wasm_bindgen]
            extern "C" {
                fn alert(s: &str);
            }

            #[wasm_bindgen]
            pub fn greet() {
                alert("hi");
            }
        "#,
    );

    let built = project.build();
    let mut module = ModuleConfig::new().parse_file(&built).unwrap();
    while module
        .customs
        .remove_raw("__wasm_bindgen_unstable")
        .is_some()
    {}
    let stripped = project.root.join("stripped.wasm");
    module.emit_wasm_file(&stripped).unwrap();

    let out_dir = project.root.join("pkg-stripped");
    fs::create_dir_all(&out_dir).unwrap();
    let err = wasm_bindgen_cli::wasm_bindgen::run_cli_with_args([
        "wasm-bindgen".as_ref(),
        "--target".as_ref(),
        "web".as_ref(),
        "--out-dir".as_ref(),
        out_dir.as_os_str(),
        stripped.as_os_str(),
    ])
    .unwrap_err();

    let err = format!("{err:#}");
    assert!(
        err.contains("`__wasm_bindgen_unstable` custom section is missing"),
        "expected an actionable missing-section error, got: {err}"
    );
    assert!(
        err.contains("strip"),
        "error should point at custom-section stripping, got: {err}"
    );
}

#[test]
fn stripped_target_features_keeps_externref() {
    // `strip = true` drops the `target_features` section, so reference types
    // must be detected from the runtime's exported externref intrinsics.
    let mut project = Project::new("stripped_target_features_keeps_externref");
    project.file(
        "src/lib.rs",
        r#"
            use wasm_bindgen::prelude::*;

            #[wasm_bindgen]
            extern "C" {
                #[wasm_bindgen(catch, js_namespace = JSON)]
                fn parse(s: &str) -> Result<JsValue, JsValue>;
            }

            #[wasm_bindgen]
            pub fn parse_ok(s: &str) -> bool {
                parse(s).is_ok()
            }
        "#,
    );
    // Catch wrappers are only generated with panic=unwind.
    project
        .cargo_cmd
        .env("RUSTUP_TOOLCHAIN", "nightly")
        .env("RUSTFLAGS", "-Cpanic=unwind -Cstrip=symbols")
        .arg("-Zbuild-std=std,panic_unwind");

    let built = project.build();
    let module = ModuleConfig::new().parse_file(&built).unwrap();
    assert!(module
        .customs
        .iter()
        .all(|(_, c)| c.name() != "target_features"));

    let out_dir = project.root.join("pkg");
    assert_cmd::cargo::cargo_bin_cmd!("wasm-bindgen")
        .arg("--target")
        .arg("nodejs")
        .arg("--out-dir")
        .arg(&out_dir)
        .arg(&built)
        .assert()
        .success()
        .stderr(str::contains("strip = true"));
    fs::write(
        out_dir.join("test.js"),
        r#"
const assert = require('node:assert/strict');
const wasm = require('./stripped_target_features_keeps_externref.js');
assert.strictEqual(wasm.parse_ok('{}'), true);
"#,
    )
    .unwrap();
    Command::new("node")
        .arg("test.js")
        .current_dir(&out_dir)
        .assert()
        .success();
}

#[test]
fn schema_mismatch_error_names_input_file() {
    // With several Wasm files in one project, the schema mismatch error must
    // say which file was built against the other wasm-bindgen version.
    let root = TARGET_DIR
        .join("cli-tests")
        .join("schema_mismatch_error_names_input_file");
    drop(fs::remove_dir_all(&root));
    fs::create_dir_all(&root).unwrap();

    let json = br#"{"schema_version":"0-mismatch","version":"0.0.0"}"#;
    let mut data = (json.len() as u32).to_le_bytes().to_vec();
    data.extend_from_slice(json);
    let mut module = walrus::Module::default();
    module.customs.add(RawCustomSection {
        name: "__wasm_bindgen_unstable".into(),
        data,
    });
    let wasm_path = root.join("mismatched.wasm");
    module.emit_wasm_file(&wasm_path).unwrap();

    let out_dir = root.join("pkg");
    fs::create_dir_all(&out_dir).unwrap();
    let err = wasm_bindgen_cli::wasm_bindgen::run_cli_with_args([
        "wasm-bindgen".as_ref(),
        "--out-dir".as_ref(),
        out_dir.as_os_str(),
        wasm_path.as_os_str(),
    ])
    .unwrap_err();

    // Format the error the same way the `wasm-bindgen` binary prints it.
    let err = format!("{err:?}");
    assert!(
        err.contains("different bindgen format"),
        "expected a schema mismatch error, got: {err}"
    );
    assert!(
        err.contains(&wasm_path.display().to_string()),
        "error should name the input file, got: {err}"
    );
    let exe = env::current_exe().unwrap();
    assert!(
        err.contains(&exe.display().to_string()),
        "error should name the running binary, got: {err}"
    );
}

const PRE_INIT_LIB: &str = r#"
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use wasm_bindgen::prelude::*;

    static RUNS: AtomicU32 = AtomicU32::new(0);
    static STARTED: AtomicBool = AtomicBool::new(false);
    static SAW_START: AtomicBool = AtomicBool::new(false);
    static TABLE: std::sync::OnceLock<Vec<u32>> = std::sync::OnceLock::new();

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = console)]
        fn log(data: &str);
    }

    #[no_mangle]
    pub extern "C" fn init() {
        RUNS.fetch_add(1, Ordering::SeqCst);
        SAW_START.store(STARTED.load(Ordering::SeqCst), Ordering::SeqCst);
        TABLE.get_or_init(|| (0..100).map(|i| i * i).collect());
        if cfg!(feature = "call_js") {
            log("from init");
        }
    }

    #[wasm_bindgen(start)]
    fn start() {
        STARTED.store(true, Ordering::SeqCst);
    }

    #[wasm_bindgen]
    pub fn report() -> String {
        format!(
            "{} {} {}",
            RUNS.load(Ordering::SeqCst),
            SAW_START.load(Ordering::SeqCst),
            TABLE.get().map(|t| t[12]).unwrap_or(0)
        )
    }
"#;

fn pre_init_project(name: &str, call_js: bool) -> Project {
    let mut project = Project::new(name);
    project.file("src/lib.rs", PRE_INIT_LIB).file(
        "Cargo.toml",
        &format!(
            "
                [package]
                name = \"{name}\"
                authors = []
                version = \"1.0.0\"
                edition = '2021'

                [dependencies]
                wasm-bindgen = {{ path = '{}' }}

                [features]
                default = [{}]
                call_js = []

                [lib]
                crate-type = ['cdylib']

                [workspace]
            ",
            REPO_ROOT.display(),
            if call_js { "\"call_js\"" } else { "" },
        ),
    );
    project
}

fn run_report(out_dir: &Path, name: &str) -> std::process::Output {
    Command::new("node")
        .arg("-e")
        .arg(format!("console.log(require('./{name}.js').report())"))
        .current_dir(out_dir)
        .output()
        .unwrap()
}

#[test]
fn pre_init_snapshot_and_runtime_agree() {
    let name = "pre_init_snapshot_and_runtime_agree";
    let mut project = pre_init_project(name, false);
    for args in [
        "--target nodejs --experimental-pre-init init --experimental-pre-init-snapshot",
        "--target nodejs --experimental-pre-init init",
    ] {
        let out_dir = project.wasm_bindgen(args).unwrap();
        let wasm = fs::read(out_dir.join(format!("{name}_bg.wasm"))).unwrap();
        let exports = wasmparser::Parser::new(0)
            .parse_all(&wasm)
            .filter_map(|p| match p.unwrap() {
                wasmparser::Payload::ExportSection(r) => Some(
                    r.into_iter()
                        .map(|e| e.unwrap().name.to_string())
                        .collect::<Vec<_>>(),
                ),
                _ => None,
            })
            .flatten()
            .collect::<Vec<_>>();
        assert!(!exports.iter().any(|e| e == "init"), "{args}: {exports:?}");
        assert!(
            !exports.iter().any(|e| e.starts_with("__wbindgen_pre_init")),
            "{args}: {exports:?}"
        );
        // It ran once, before the start function, in both modes.
        let output = run_report(&out_dir, name);
        assert!(output.status.success(), "{args}: {output:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "1 false 144\n",
            "{args}"
        );
    }
}

#[test]
fn pre_init_calling_js_fails_in_both_modes() {
    let name = "pre_init_calling_js_fails_in_both_modes";
    let mut project = pre_init_project(name, true);
    let err = project
        .wasm_bindgen(
            "--target nodejs --experimental-pre-init init --experimental-pre-init-snapshot",
        )
        .unwrap_err();
    assert!(
        format!("{err:?}").contains("pre-init called JavaScript"),
        "{err:?}"
    );
    let out_dir = project
        .wasm_bindgen("--target nodejs --experimental-pre-init init")
        .unwrap();
    let output = run_report(&out_dir, name);
    assert!(!output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("pre-init: init called JavaScript"),
        "{output:?}"
    );
}

#[test]
fn pre_init_rejects_a_wasm_bindgen_export() {
    let name = "pre_init_rejects_a_wasm_bindgen_export";
    let mut project = pre_init_project(name, false);
    for args in [
        "--target nodejs --experimental-pre-init report --experimental-pre-init-snapshot",
        "--target nodejs --experimental-pre-init report",
    ] {
        let err = project.wasm_bindgen(args).unwrap_err();
        assert!(
            format!("{err:?}").contains("is a `#[wasm_bindgen]` export"),
            "{args}: {err:?}"
        );
    }
}

const PRE_INIT_LISTED_LIB: &str = r#"
    use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
    use wasm_bindgen::prelude::*;

    static ORDER: AtomicU32 = AtomicU32::new(0);

    #[used]
    #[link_section = "__wasm_bindgen_pre_init"]
    static LISTED: [u8; 7] = *b"listed\0";

    #[no_mangle]
    pub extern "C" fn init() {
        ORDER.store(ORDER.load(SeqCst) * 10 + 1, SeqCst);
    }

    #[no_mangle]
    pub extern "C" fn listed() {
        ORDER.store(ORDER.load(SeqCst) * 10 + 2, SeqCst);
    }

    #[wasm_bindgen]
    pub fn report() -> u32 {
        ORDER.load(SeqCst)
    }
"#;

/// The exports named with `--experimental-pre-init` run, then the ones the
/// module lists, whether or not the snapshot is taken.
#[test]
fn pre_init_runs_named_and_listed_exports() {
    let name = "pre_init_runs_named_and_listed_exports";
    let mut project = pre_init_project(name, false);
    project.file("src/lib.rs", PRE_INIT_LISTED_LIB);
    for (args, expected) in [
        ("--target nodejs", "2\n"),
        ("--target nodejs --experimental-pre-init-snapshot", "2\n"),
        ("--target nodejs --experimental-pre-init init", "12\n"),
        (
            "--target nodejs --experimental-pre-init init --experimental-pre-init-snapshot",
            "12\n",
        ),
        // Naming a listed export again doesn't run it twice.
        (
            "--target nodejs --experimental-pre-init listed --experimental-pre-init init",
            "21\n",
        ),
    ] {
        let out_dir = project.wasm_bindgen(args).unwrap();
        let output = run_report(&out_dir, name);
        assert!(output.status.success(), "{args}: {output:?}");
        assert_eq!(String::from_utf8_lossy(&output.stdout), expected, "{args}");
    }
}

const PRE_INIT_ONLY_IMPORT_LIB: &str = r#"
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    use wasm_bindgen::prelude::*;

    static VERBOSE: AtomicBool = AtomicBool::new(false);

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = "onlyPreInitReaches")]
        fn only_pre_init_reaches();
    }

    #[no_mangle]
    pub extern "C" fn init() {
        if VERBOSE.load(SeqCst) {
            only_pre_init_reaches();
        }
    }

    #[wasm_bindgen]
    pub fn set_verbose() {
        VERBOSE.store(true, SeqCst);
    }
"#;

/// After the snapshot, an import only the pre-init function reached is gone
/// from the JS as well as the module.
#[test]
fn pre_init_snapshot_drops_imports_only_it_reached_from_the_js() {
    let name = "pre_init_snapshot_drops_imports_only_it_reached_from_the_js";
    let mut project = pre_init_project(name, false);
    project.file("src/lib.rs", PRE_INIT_ONLY_IMPORT_LIB);
    for (args, kept) in [
        ("--target nodejs --experimental-pre-init init", true),
        (
            "--target nodejs --experimental-pre-init init --experimental-pre-init-snapshot",
            false,
        ),
    ] {
        let out_dir = project.wasm_bindgen(args).unwrap();
        let js = fs::read_to_string(out_dir.join(format!("{name}.js"))).unwrap();
        assert_eq!(js.contains("onlyPreInitReaches"), kept, "{args}: {js}");
    }
}

#[test]
fn pre_init_without_the_export_changes_nothing() {
    let name = "pre_init_without_the_export_changes_nothing";
    let mut project = pre_init_project(name, false);
    let plain = project.wasm_bindgen("--target nodejs").unwrap();
    let with_flag = project
        .wasm_bindgen(
            "--target nodejs --experimental-pre-init missing --experimental-pre-init-snapshot",
        )
        .unwrap();
    for file in [format!("{name}_bg.wasm"), format!("{name}.js")] {
        assert_eq!(
            fs::read(plain.join(&file)).unwrap(),
            fs::read(with_flag.join(&file)).unwrap(),
            "{file}"
        );
    }
}
