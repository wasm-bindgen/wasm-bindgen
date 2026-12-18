//! A test suite to check the reference JS and Wasm output of the `wasm-bindgen`
//! library.
//!
//! This is intended as an end-to-end integration test where we can track
//! changes to the JS and Wasm output.
//!
//! Tests are located in `reference/*.rs` files and are accompanied with sibling
//! `*.js` files and `*.wat` files with the expected output of the `*.rs`
//! compilation. Use `BLESS=1` in the environment to automatically update all
//! tests.
//!
//! ## Dependencies
//!
//! By default, tests only have access to the `wasm-bindgen` and
//! `wasm-bindgen-futures` crates. Additional crates can be used by declaring
//! them as dependencies using a comment at the top of the test file.
//! For example:
//!
//! ```rust
//! // DEPENDENCY: web-sys = { path = '{root}/crates/web-sys', features = ['console', 'Url', 'MediaSourceReadyState'] }
//! ```
//!
//! This will add the `web-sys` crate as a dependency to the test, allowing the
//! test to use the `console`, `Url`, and `MediaSourceReadyState` features, as
//! well as the `web-sys` crate itself.
//!
//! Note that the `{root}` placeholder will be replaced with the path to the
//! root of the `wasm-bindgen` repository.
//!
//! Multiple dependencies can be declared in a single test file using multiple
//! `DEPENDENCY:` comments.
//!
//! ## Custom CLI flags
//!
//! By default, tests will use the `bundler` target. Custom CLI flags can be
//! passed to the `wasm-bindgen` CLI by declaring them in a comment at the top
//! of the test file. For example:
//!
//! ```rust
//! // FLAGS: --target=web --reference-types
//! ```
//!
//! Multiple comments can be used to run the test multiple times with different
//! flags.
//!
//! ```rust
//! // FLAGS: --target=web
//! // FLAGS: --target=nodejs
//! ```

use crate::{run_wasm_bindgen, Project, REPO_ROOT, TARGET_DIR};
use anyhow::Result;
use assert_cmd::Command;
use regex::Regex;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use walrus::{
    ElementItems, ElementKind, ExportItem, FunctionKind, ImportKind, Module, ModuleConfig,
};

macro_rules! regex {
    ($re:literal) => {{
        static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new($re).unwrap());
        &*RE
    }};
}

// A helper to remove unstable parts of the output like function indices
// and hash values, while ensuring that the replacement names stay consistent
// between all output files.
#[derive(Default)]
struct Sanitizer {
    prev_replacements: HashMap<String, usize>,
}

impl Sanitizer {
    fn sanitize_one<'s>(
        &mut self,
        s: &'s str,
        regex: &Regex,
        replacement: impl Fn(usize) -> String,
    ) -> Cow<'s, str> {
        regex.replace_all(s, |caps: &regex::Captures| {
            let index = self.prev_replacements.len();

            let index = self
                .prev_replacements
                .entry(caps[0].to_string())
                .or_insert(index);

            replacement(*index)
        })
    }

    fn sanitize(&mut self, s: &str) -> String {
        // Generic-import/cast descriptors for closures contain unstable function indices, so we need to sanitize the hash.
        let s = self.sanitize_one(s, regex!(r"__wbindgen_generic_[0-9a-f]{16}"), |idx| {
            format!("__wbindgen_generic_{idx:016x}")
        });

        // `h...` are mangled generic function names with unstable type IDs.
        let s = self.sanitize_one(&s, regex!(r"h[0-9a-f]{16}"), |idx| format!("h{idx:016x}"));

        // Crate disambiguators in v0-demangled symbol names (`crate[<hash>]::`
        // in raw names, `crate_<hash>___` once sanitized into shim names) are
        // unstable across compiler and crate versions. The hex hash is printed
        // without leading zeros, so it can be shorter than 16 characters.
        let s = self.sanitize_one(&s, regex!(r"_[0-9a-f]{1,16}___"), |idx| {
            format!("_{idx:016x}___")
        });
        let s = self.sanitize_one(&s, regex!(r"\[[0-9a-f]{1,16}\]::"), |idx| {
            format!("[{idx:016x}]::")
        });

        // Cast descriptors contain `Closure`'s `Debug` impl which has unstable function indices.
        let s = self.sanitize_one(&s, regex!(r"_idx: \d+,"), |idx| format!("_idx: {idx},"));

        s.into_owned()
    }

    fn assert_same(&mut self, output: &str, expected: &Path) -> Result<()> {
        let mut output = self.sanitize(output);
        let is_wat = expected.extension().and_then(|ext| ext.to_str()) == Some("wat");
        if is_wat {
            output = canonicalize_wat_types(&output);
        }
        if env::var("BLESS").is_ok() {
            fs::write(expected, output.as_bytes())?;
        } else {
            let mut expected = fs::read_to_string(expected)?;
            if is_wat {
                expected = canonicalize_wat_types(&expected);
            }
            pretty_assertions::assert_str_eq!(expected, output);
        }
        Ok(())
    }
}

fn canonicalize_wat_types(wat: &str) -> String {
    #[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    struct TypeDef {
        old_idx: usize,
        signature: String,
    }

    let defs = regex!(r"(?m)^(\s*)\(type \(;(\d+);\) (.+)\)$")
        .captures_iter(wat)
        .map(|caps| TypeDef {
            old_idx: caps[2].parse().unwrap(),
            signature: caps[3].to_owned(),
        })
        .collect::<Vec<_>>();

    if defs.len() <= 1 {
        return wat.to_owned();
    }

    let mut sorted_defs = defs.clone();
    sorted_defs.sort_by(|a, b| {
        a.signature
            .cmp(&b.signature)
            .then(a.old_idx.cmp(&b.old_idx))
    });

    let type_index_map = sorted_defs
        .iter()
        .enumerate()
        .map(|(new_idx, def)| (def.old_idx, new_idx))
        .collect::<HashMap<_, _>>();

    let type_indent = regex!(r"(?m)^(\s*)\(type \(;\d+;\) .+\)$")
        .captures(wat)
        .map(|caps| caps[1].to_owned())
        .unwrap_or_else(|| "  ".to_owned());

    let mut lines = Vec::new();
    let mut inserted_types = false;
    for line in wat.lines() {
        if regex!(r"^(\s*)\(type \(;(\d+);\) (.+)\)$").is_match(line) {
            if !inserted_types {
                for (new_idx, def) in sorted_defs.iter().enumerate() {
                    lines.push(format!(
                        "{type_indent}(type (;{new_idx};) {})",
                        def.signature
                    ));
                }
                inserted_types = true;
            }
            continue;
        }
        lines.push(line.to_owned());
    }

    let mut canonicalized = lines.join("\n");
    if wat.ends_with('\n') {
        canonicalized.push('\n');
    }

    regex!(r"\(type (\d+)\)")
        .replace_all(&canonicalized, |caps: &regex::Captures| {
            let old_idx = caps[1].parse::<usize>().unwrap();
            format!("(type {})", type_index_map[&old_idx])
        })
        .into_owned()
}

#[rstest::rstest]
fn runtest(
    #[base_dir = "tests/reference"]
    #[files("*.rs")]
    test: PathBuf,
) -> Result<()> {
    // panic-unwind.rs and panic-unwind-legacy.rs require nightly +
    // `-Zbuild-std=std,panic_unwind`, so they are exercised by the dedicated
    // `runtest_panic_unwind` / `runtest_panic_unwind_legacy` tests below.
    if matches!(
        test.file_stem().and_then(|s| s.to_str()),
        Some("panic-unwind") | Some("panic-unwind-legacy")
    ) {
        return Ok(());
    }
    runtest_batched(test)
}

#[test]
fn runtest_panic_unwind() -> Result<()> {
    let mut test = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    test.push("tests");
    test.push("reference");
    test.push("panic-unwind.rs");

    runtest_with_opts(test, None, |command| {
        command
            .env("RUSTUP_TOOLCHAIN", "nightly")
            .env("RUSTFLAGS", "-C panic=unwind")
            .arg("-Zbuild-std=std,panic_unwind");
    })
}

#[test]
fn runtest_panic_unwind_legacy() -> Result<()> {
    let mut test = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    test.push("tests");
    test.push("reference");
    test.push("panic-unwind-legacy.rs");

    runtest_with_opts(test, None, |command| {
        command
            .env("RUSTUP_TOOLCHAIN", "nightly")
            .env(
                "RUSTFLAGS",
                "-C panic=unwind -Cllvm-args=-wasm-use-legacy-eh",
            )
            .arg("-Zbuild-std=std,panic_unwind");
    })
}

#[test]
fn runtest_targets_atomics() -> Result<()> {
    let mut test = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    test.push("tests");
    test.push("reference");
    test.push("targets.rs");

    runtest_with_opts(test, Some("atomics"), |command| {
        command
            .env("RUSTUP_TOOLCHAIN", "nightly")
            .env(
                "RUSTFLAGS",
                "-Ctarget-feature=+atomics \
                -Clink-args=--shared-memory \
                -Clink-args=--max-memory=1073741824 \
                -Clink-args=--import-memory \
                -Clink-args=--export=__wasm_init_tls \
                -Clink-args=--export=__tls_size \
                -Clink-args=--export=__tls_align \
                -Clink-args=--export=__tls_base",
            )
            .arg("-Zbuild-std=std,panic_abort");
    })
}

#[test]
fn no_duplicate_wasm_export_in_node_esm_atomics_debug() -> Result<()> {
    let mut test = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    test.push("tests");
    test.push("reference");
    test.push("targets.rs");

    let mut project = Project::new("targets_reftest_atomics_debug_no_duplicate_wasm_export");
    project.dep("wasm-bindgen-futures = { path = '{root}/crates/futures' }");
    project
        .cargo_cmd
        .env("RUSTUP_TOOLCHAIN", "nightly")
        .env(
            "RUSTFLAGS",
            "-Ctarget-feature=+atomics \
            -Clink-args=--shared-memory \
            -Clink-args=--max-memory=1073741824 \
            -Clink-args=--import-memory \
            -Clink-args=--export=__wasm_init_tls \
            -Clink-args=--export=__tls_size \
            -Clink-args=--export=__tls_align \
            -Clink-args=--export=__tls_base",
        )
        .arg("-Zbuild-std=std,panic_abort");
    project.file_link("src/lib.rs", &test);

    let out_dir = project
        .wasm_bindgen("--target=experimental-nodejs-module --debug --out-name reference_test")?;
    let js = fs::read_to_string(out_dir.join("reference_test.js"))?;
    let export_count = js.matches("export { wasm as __wasm").count();
    assert_eq!(
        export_count, 1,
        "expected exactly one ESM __wasm export, found {export_count}"
    );
    Ok(())
}

#[test]
fn runtest_targets_mvp() -> Result<()> {
    let mut test = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    test.push("tests");
    test.push("reference");
    test.push("targets.rs");

    runtest_with_opts(test, Some("mvp"), |command| {
        command
            .env("RUSTUP_TOOLCHAIN", "nightly")
            .env("RUSTFLAGS", "-C target-cpu=mvp")
            .arg("-Zbuild-std=std,panic_abort");
    })
}

fn runtest_with_opts(
    test: PathBuf,
    suffix: Option<&str>,
    f: impl FnOnce(&mut Command),
) -> Result<()> {
    let contents = fs::read_to_string(&test)?;
    let stem = test.file_stem().unwrap().to_str().unwrap();

    let mut name = stem.replace('-', "_") + "_reftest";

    if let Some(suffix) = suffix {
        name.push('_');
        name.push_str(suffix);
    }

    let mut project = Project::new(name);

    // parse additional dependency declarations
    project.dep("wasm-bindgen-futures = { path = '{root}/crates/futures' }");

    f(&mut project.cargo_cmd);

    contents
        .lines()
        .filter_map(|l| l.strip_prefix("// DEPENDENCY: "))
        .for_each(|dep| {
            project.dep(dep);
        });

    project.file_link("src/lib.rs", &test);

    // These tests each use a distinct nightly toolchain/`RUSTFLAGS`/`-Zbuild-std`
    // combination, so unlike `runtest_batched` there's no benefit to sharing a
    // single Cargo invocation across tests here -- each one is already the only
    // test using its particular flags.
    let wasm = project.build();
    let pkg_root = project.root.join("pkg");
    compare_reference_output(&test, stem, suffix, &wasm, &pkg_root)
}

/// Every "plain" reference test -- default (stable) toolchain, default
/// `wasm32-unknown-unknown` target, no extra `RUSTFLAGS` -- is compiled as a
/// member of one shared Cargo workspace built with a single `cargo build`,
/// rather than each test spawning its own `cargo build` subprocess.
///
/// This matters because every `cargo build` invocation has to take an
/// exclusive lock on Cargo's package cache and on the shared target
/// directory before it can even check whether anything needs rebuilding
/// (`Blocking waiting for file lock on package cache` / `... build
/// directory`). With ~50 reference tests each spawning their own `cargo
/// build`, those invocations end up almost entirely serialized on that lock
/// regardless of test-harness parallelism, and the effect is much worse right
/// after `wasm-bindgen`'s own source changes (exactly when you need to bless
/// the tests), since every one of those processes simultaneously discovers
/// the shared `wasm-bindgen`/`wasm-bindgen-macro` dependency is stale. Building
/// everything in one `cargo build --workspace` call instead means Cargo
/// resolves dependencies and takes that lock exactly once.
struct ReferenceWorkspace {
    /// Maps a test file stem (e.g. `"closures"`) to the crate/package name of
    /// its member in the shared workspace (e.g. `"closures_reftest"`).
    names: HashMap<String, String>,
    root: PathBuf,
}

impl ReferenceWorkspace {
    fn wasm_path(&self, stem: &str) -> PathBuf {
        let mut built = TARGET_DIR.to_path_buf();
        built.push("wasm32-unknown-unknown");
        built.push("debug");
        built.push(&self.names[stem]);
        built.set_extension("wasm");
        built
    }

    fn pkg_root(&self, stem: &str) -> PathBuf {
        self.root.join(&self.names[stem]).join("pkg")
    }
}

static REFERENCE_WORKSPACE: LazyLock<Result<ReferenceWorkspace, String>> =
    LazyLock::new(|| build_reference_workspace().map_err(|e| format!("{e:#}")));

fn build_reference_workspace() -> Result<ReferenceWorkspace> {
    let root = TARGET_DIR.join("cli-tests").join("reference-workspace");
    drop(fs::remove_dir_all(&root));
    fs::create_dir_all(&root)?;

    let mut test_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    test_dir.push("tests");
    test_dir.push("reference");

    let mut names = HashMap::new();
    let mut members = Vec::new();

    let mut entries: Vec<_> = fs::read_dir(&test_dir)?
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("rs"))
        .collect();
    entries.sort();

    for path in entries {
        let stem = path.file_stem().unwrap().to_str().unwrap().to_owned();

        // These require a nightly toolchain + `-Zbuild-std` with their own
        // unique `RUSTFLAGS`, so they're built individually by
        // `runtest_with_opts` instead of joining this shared workspace.
        if matches!(stem.as_str(), "panic-unwind" | "panic-unwind-legacy") {
            continue;
        }

        let name = stem.replace('-', "_") + "_reftest";
        let member_dir = root.join(&name);
        fs::create_dir_all(member_dir.join("src"))?;

        let contents = fs::read_to_string(&path)?;
        let mut deps = "wasm-bindgen = { path = '{root}' }\n\
             wasm-bindgen-futures = { path = '{root}/crates/futures' }\n"
            .to_owned();
        for dep in contents
            .lines()
            .filter_map(|l| l.strip_prefix("// DEPENDENCY: "))
        {
            deps.push_str(dep);
            deps.push('\n');
        }
        let deps = deps.replace("{root}", REPO_ROOT.to_str().unwrap());

        fs::write(
            member_dir.join("Cargo.toml"),
            format!(
                "[package]\n\
                 name = \"{name}\"\n\
                 version = \"1.0.0\"\n\
                 edition = \"2021\"\n\
                 \n\
                 [dependencies]\n\
                 {deps}\n\
                 [lib]\n\
                 crate-type = [\"cdylib\"]\n"
            ),
        )?;

        #[cfg(unix)]
        std::os::unix::fs::symlink(&path, member_dir.join("src/lib.rs"))?;
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(&path, member_dir.join("src/lib.rs"))?;

        members.push(name.clone());
        names.insert(stem, name);
    }

    let members_toml = members
        .iter()
        .map(|m| format!("    \"{m}\",\n"))
        .collect::<String>();
    fs::write(
        root.join("Cargo.toml"),
        format!(
            "[workspace]\n\
             resolver = \"2\"\n\
             members = [\n\
             {members_toml}\
             ]\n\
             \n\
             [profile.dev]\n\
             codegen-units = 1\n"
        ),
    )?;

    let output = Command::new("cargo")
        .current_dir(&root)
        .arg("build")
        .arg("--target")
        .arg("wasm32-unknown-unknown")
        .env("CARGO_TARGET_DIR", &*TARGET_DIR)
        .output()?;
    if !output.status.success() {
        anyhow::bail!(
            "failed to build shared reference-test workspace:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    Ok(ReferenceWorkspace { names, root })
}

fn runtest_batched(test: PathBuf) -> Result<()> {
    let workspace = REFERENCE_WORKSPACE
        .as_ref()
        .map_err(|e| anyhow::anyhow!("{e}"))?;

    let stem = test.file_stem().unwrap().to_str().unwrap();
    let wasm = workspace.wasm_path(stem);
    let pkg_root = workspace.pkg_root(stem);
    compare_reference_output(&test, stem, None, &wasm, &pkg_root)
}

/// Runs the `wasm-bindgen` CLI against an already-built `wasm` artifact (once
/// per `// FLAGS:` comment, or once with default flags if there are none) and
/// compares its output against the checked-in reference files next to `test`.
fn compare_reference_output(
    test: &Path,
    stem: &str,
    suffix: Option<&str>,
    wasm: &Path,
    pkg_root: &Path,
) -> Result<()> {
    let contents = fs::read_to_string(test)?;

    // parse target declarations
    let mut all_flags: Vec<_> = contents
        .lines()
        .filter_map(|l| l.strip_prefix("// FLAGS: "))
        .map(|l| l.trim())
        .collect();
    if all_flags.is_empty() {
        all_flags.push("");
    }

    for &flags in &all_flags {
        // extract the target from the flags
        let target = flags
            .split_whitespace()
            .find_map(|f| f.strip_prefix("--target="))
            .unwrap_or("bundler");

        let out_dir = run_wasm_bindgen(
            wasm,
            pkg_root,
            &format!("{flags} --out-name reference_test"),
        )
        .unwrap();

        // suffix the file name with the sanitized flags
        let test = if all_flags.len() > 1 || suffix.is_some() {
            let mut base_file_name = stem.to_owned();

            for chunk in flags.split(|c: char| !c.is_ascii_alphanumeric()) {
                if !chunk.is_empty() {
                    base_file_name.push('-');
                    base_file_name.push_str(chunk);
                }
            }

            if let Some(suffix) = suffix {
                base_file_name.push('-');
                base_file_name.push_str(suffix);
            }

            test.with_file_name(base_file_name)
        } else {
            test.to_owned()
        };

        let mut sanitizer = Sanitizer::default();

        // These targets care about the `_bg.js` output.
        if target == "bundler" {
            let bg = fs::read_to_string(out_dir.join("reference_test_bg.js"))?;
            sanitizer.assert_same(&bg, &test.with_extension("bg.js"))?;
        }

        let js = fs::read_to_string(out_dir.join("reference_test.js"))?;
        sanitizer.assert_same(&js, &test.with_extension("js"))?;

        // The JS of a crate that the linker left out is imported and not
        // written.
        for file in ["reference_test.js", "reference_test_bg.js"] {
            let Ok(js) = fs::read_to_string(out_dir.join(file)) else {
                continue;
            };
            for snippet in regex!(r#"["']\./(snippets/[^"']+)["']"#).captures_iter(&js) {
                let snippet = &snippet[1];
                assert!(
                    out_dir.join(snippet).is_file(),
                    "`{file}` imports `{snippet}`, which was not written"
                );
            }
        }

        let wat = sanitize_wasm(out_dir.join("reference_test_bg.wasm"))?;
        sanitizer.assert_same(&wat, &test.with_extension("wat"))?;

        let d_ts = fs::read_to_string(out_dir.join("reference_test.d.ts"))?;
        sanitizer.assert_same(&d_ts, &test.with_extension("d.ts"))?;
    }

    Ok(())
}

fn sanitize_wasm(wasm: PathBuf) -> Result<String> {
    // Clean up the Wasm module by removing all function
    // implementations/instructions, data sections, etc. This'll help us largely
    // only deal with exports/imports which is all we're really interested in.
    let mut module = ModuleConfig::new()
        .generate_producers_section(false)
        .parse_file(wasm)?;

    sanitize_local_funcs(&mut module);

    let ids = module.data.iter().map(|d| d.id()).collect::<Vec<_>>();
    for id in ids {
        module.data.delete(id);
    }
    for mem in module.memories.iter_mut() {
        mem.data_segments.drain();
    }
    let ids = module.elements.iter().map(|d| d.id()).collect::<Vec<_>>();
    for id in ids {
        module.elements.delete(id);
    }
    for table in module.tables.iter_mut() {
        // The function table comes from LLVM and has different size between platforms.
        if table.element_ty == walrus::RefType::FUNCREF {
            table.initial = 0;
            table.maximum = None;
        }
        table.elem_segments.drain();
    }
    let ids = module
        .exports
        .iter()
        .filter(|e| matches!(e.item, ExportItem::Global(_)))
        .map(|d| d.id())
        .collect::<Vec<_>>();
    for id in ids {
        module.exports.delete(id);
    }
    // Prevent imports from being GC'd away as we want to see them in snapshots.
    let temp_element_id = module.elements.add(
        ElementKind::Declared,
        ElementItems::Functions(
            module
                .imports
                .iter()
                .filter_map(|i| match i.kind {
                    ImportKind::Function(f) => {
                        // Preserve but delete name as it's not cross-platform.
                        module.funcs.get_mut(f).name = None;
                        Some(f)
                    }
                    _ => None,
                })
                .collect(),
        ),
    );
    // Imported globals, such as `--js-string-builtins` string constants, are
    // only used by the removed element segments, so restore them after the GC.
    let global_imports = module
        .imports
        .iter()
        .filter_map(|i| match i.kind {
            ImportKind::Global(g) => {
                let g = module.globals.get(g);
                Some((i.module.clone(), i.name.clone(), g.ty, g.mutable, g.shared))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    walrus::passes::gc::run(&mut module);
    module.elements.delete(temp_element_id);
    for (module_name, name, ty, mutable, shared) in global_imports {
        if module.imports.find(&module_name, &name).is_none() {
            module.add_import_global(&module_name, &name, ty, mutable, shared);
        }
    }
    // Sort imports for deterministic snapshot.
    std::mem::take(&mut module.imports)
        .iter()
        .map(|i| ((&i.module, &i.name), i.kind.clone()))
        .collect::<BTreeMap<_, _>>()
        .into_iter()
        .for_each(|((module_name, name), kind)| {
            module.imports.add(module_name, name, kind);
        });
    wasmprinter::print_bytes(module.emit_wasm())
}

/// Sort all exported local functions by export order, and remove their bodies.
///
/// This removes inconsistency between toolchains on different OS producing
/// local functions in different order, even though exports are consistent.
fn sanitize_local_funcs(module: &mut Module) {
    let func_ids: Vec<_> = module
        .exports
        .iter()
        .filter_map(|e| match e.item {
            ExportItem::Function(f)
                if matches!(module.funcs.get(f).kind, FunctionKind::Local(_)) =>
            {
                Some(f)
            }
            _ => None,
        })
        .collect();

    for id in func_ids {
        let old_name = module.funcs.get_mut(id).name.take();
        // Replace with an empty function. This ensures two things:
        // 1. Because we replace in export order, the new local functions are sorted in the same way.
        // 2. New functions don't have any instructions, which is what we want for comparisons anyway.
        let new_id = module.replace_exported_func(id, |_| {}).unwrap();
        module.funcs.get_mut(new_id).name = old_name;
    }
}

#[test]
fn canonicalize_wat_types_ignores_type_order() {
    let left = r#"(module
  (type (;0;) (func (param i64 i64) (result i64 i64)))
  (type (;1;) (func (result i32 i32 i32)))
  (type (;2;) (func (param i32 i32) (result i32 i32)))
  (func $"echo_i128 multivalue shim" (;0;) (type 0) (param i64 i64) (result i64 i64))
  (func $"result_i32 multivalue shim" (;1;) (type 1) (result i32 i32 i32))
  (func $"echo_string multivalue shim" (;2;) (type 2) (param i32 i32) (result i32 i32))
)
"#;
    let right = r#"(module
  (type (;0;) (func (param i32 i32) (result i32 i32)))
  (type (;1;) (func (param i64 i64) (result i64 i64)))
  (type (;2;) (func (result i32 i32 i32)))
  (func $"echo_i128 multivalue shim" (;0;) (type 1) (param i64 i64) (result i64 i64))
  (func $"result_i32 multivalue shim" (;1;) (type 2) (result i32 i32 i32))
  (func $"echo_string multivalue shim" (;2;) (type 0) (param i32 i32) (result i32 i32))
)
"#;

    let left = canonicalize_wat_types(left);
    let right = canonicalize_wat_types(right);
    assert_eq!(left, right);
    assert_eq!(left, canonicalize_wat_types(&left));
}
