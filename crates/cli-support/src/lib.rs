use anyhow::{bail, Context, Error};
use rayon::iter::ParallelIterator;
use std::collections::{hash_map::Entry, BTreeMap, HashMap, HashSet};
use std::env;
use std::fs;
use std::mem;
use std::path::{Path, PathBuf};
use std::str;
use walrus::Module;

pub(crate) const PLACEHOLDER_MODULE: &str = "__wbindgen_placeholder__";
/// The module that JS String Builtins string constants are imported from, as
/// named by the WebAssembly ESM integration and passed as
/// `importedStringConstants` when wasm-bindgen compiles the module itself.
pub(crate) const STRING_CONSTANTS_MODULE: &str = "wasm:js/string-constants";

/// The fixed layout of the `externref` table and JS heap: slots below
/// `INITIAL_HEAP_OFFSET` are the stack, followed by `INITIAL_HEAP_VALUES`.
/// Must be kept in sync with `src/rt/mod.rs` of the `wasm-bindgen` crate.
pub(crate) const INITIAL_HEAP_OFFSET: usize = 1024;
pub(crate) const INITIAL_HEAP_VALUES: &[&str] = &["undefined", "null", "true", "false"];
/// The fixed handle of `null`, its position in `INITIAL_HEAP_VALUES`.
pub(crate) const NULL_HANDLE: usize = INITIAL_HEAP_OFFSET + 1;

mod decode;
mod descriptor;
mod descriptors;
mod externref;
mod interpreter;
mod intrinsic;
mod js;
mod multivalue;
mod suggest;
mod transforms;
pub mod wasm2es6js;

pub use transforms::pre_init::emscripten::{
    shift_source_map, write_snapshot as write_pre_init_snapshot,
};
pub use transforms::pre_init::PreInitMode;
mod wasm_conventions;
mod wit;

pub struct Bindgen {
    input: Input,
    out_name: Option<String>,
    mode: OutputMode,
    debug: bool,
    typescript: bool,
    omit_imports: bool,
    demangle: bool,
    keep_lld_exports: bool,
    export_wasm: bool,
    keep_debug: bool,
    split_debug_info: bool,
    debug_info_url: Option<String>,
    source_map: bool,
    source_map_url: Option<String>,
    source_map_variables: bool,
    remove_name_section: bool,
    remove_producers_section: bool,
    omit_default_module_path: bool,
    ts_typed_array_buffers: bool,
    emit_start: bool,
    externref: bool,
    multi_value: bool,
    encode_into: EncodeInto,
    split_linked_modules: bool,
    generate_reset_state: bool,
    force_enable_abort_handler: bool,
    js_string_builtins: bool,
    pre_init_exports: Vec<String>,
    pre_init_mode: PreInitMode,
}

pub struct Output {
    module: walrus::Module,
    stem: String,
    split_debug_info: bool,
    debug_info_url: Option<String>,
    source_map: bool,
    source_map_url: Option<String>,
    generated: Generated,
}

struct Generated {
    mode: OutputMode,
    js: String,
    ts: String,
    start: Option<String>,
    snippets: BTreeMap<String, Vec<String>>,
    local_modules: HashMap<String, String>,
    npm_dependencies: HashMap<String, (PathBuf, String)>,
    typescript: bool,
    /// For `OutputMode::Emscripten` only: the contents of a sidecar file
    /// emcc loads via `--extern-pre-js`, containing ESM `import` statements
    /// that must live at module top-level. Empty for other modes.
    emscripten_extern_pre_js: String,
}

#[derive(Clone)]
enum OutputMode {
    Bundler { browser_only: bool },
    Web,
    NoModules { global: String },
    Node { module: bool },
    Deno,
    Module,
    Emscripten,
}

enum Input {
    Path(PathBuf),
    Module(Module, String),
    Bytes(Vec<u8>, String),
    None,
}

#[derive(Debug, Clone, Copy)]
pub enum EncodeInto {
    Test,
    Always,
    Never,
}

impl Bindgen {
    pub fn new() -> Bindgen {
        let externref =
            env::var("WASM_BINDGEN_ANYREF").is_ok() || env::var("WASM_BINDGEN_EXTERNREF").is_ok();
        let multi_value = env::var("WASM_BINDGEN_MULTI_VALUE").is_ok();
        // How an Emscripten build asks for the snapshot, since emcc runs
        // wasm-bindgen with arguments of its own.
        let pre_init_mode = if env::var_os("WASM_BINDGEN_PRE_INIT_SNAPSHOT").is_some() {
            PreInitMode::Snapshot
        } else {
            PreInitMode::Runtime
        };
        Bindgen {
            input: Input::None,
            out_name: None,
            mode: OutputMode::Bundler {
                browser_only: false,
            },
            debug: false,
            typescript: false,
            omit_imports: false,
            demangle: true,
            keep_lld_exports: false,
            export_wasm: false,
            keep_debug: false,
            split_debug_info: false,
            debug_info_url: None,
            source_map: false,
            source_map_url: None,
            source_map_variables: false,
            remove_name_section: false,
            remove_producers_section: false,
            emit_start: true,
            externref,
            multi_value,
            encode_into: EncodeInto::Test,
            omit_default_module_path: true,
            ts_typed_array_buffers: false,
            split_linked_modules: false,
            generate_reset_state: false,
            force_enable_abort_handler: false,
            js_string_builtins: false,
            pre_init_exports: Vec::new(),
            pre_init_mode,
        }
    }

    pub fn input_path<P: AsRef<Path>>(&mut self, path: P) -> &mut Bindgen {
        self.input = Input::Path(path.as_ref().to_path_buf());
        self
    }

    pub fn out_name(&mut self, name: &str) -> &mut Bindgen {
        self.out_name = Some(name.to_string());
        self
    }

    #[deprecated = "automatically detected via `-Ctarget-feature=+reference-types`"]
    pub fn reference_types(&mut self, enable: bool) -> &mut Bindgen {
        self.externref = enable;
        self
    }

    /// Explicitly specify the already parsed input module.
    pub fn input_module(&mut self, name: &str, module: Module) -> &mut Bindgen {
        let name = name.to_string();
        self.input = Input::Module(module, name);
        self
    }

    /// Specify the input as the provided Wasm bytes.
    pub fn input_bytes(&mut self, name: &str, bytes: Vec<u8>) -> &mut Bindgen {
        let name = name.to_string();
        self.input = Input::Bytes(bytes, name);
        self
    }

    fn switch_mode(&mut self, mode: OutputMode, flag: &str) -> Result<(), Error> {
        match self.mode {
            OutputMode::Bundler { .. } => self.mode = mode,
            _ => bail!("cannot specify `{flag}` with another output mode already specified"),
        }
        Ok(())
    }

    pub fn nodejs(&mut self, node: bool) -> Result<&mut Bindgen, Error> {
        if node {
            self.switch_mode(OutputMode::Node { module: false }, "--target nodejs")?;
        }
        Ok(self)
    }

    pub fn nodejs_module(&mut self, node: bool) -> Result<&mut Bindgen, Error> {
        if node {
            self.switch_mode(
                OutputMode::Node { module: true },
                "--target experimental-nodejs-module",
            )?;
        }
        Ok(self)
    }

    pub fn bundler(&mut self, bundler: bool) -> Result<&mut Bindgen, Error> {
        if bundler {
            self.switch_mode(
                OutputMode::Bundler {
                    browser_only: false,
                },
                "--target bundler",
            )?;
        }
        Ok(self)
    }

    pub fn web(&mut self, web: bool) -> Result<&mut Bindgen, Error> {
        if web {
            self.switch_mode(OutputMode::Web, "--target web")?;
        }
        Ok(self)
    }

    pub fn no_modules(&mut self, no_modules: bool) -> Result<&mut Bindgen, Error> {
        if no_modules {
            self.switch_mode(
                OutputMode::NoModules {
                    global: "wasm_bindgen".to_string(),
                },
                "--target no-modules",
            )?;
        }
        Ok(self)
    }

    pub fn browser(&mut self, browser: bool) -> Result<&mut Bindgen, Error> {
        if browser {
            match &mut self.mode {
                OutputMode::Bundler { browser_only } => *browser_only = true,
                _ => bail!("cannot specify `--browser` with other output types"),
            }
        }
        Ok(self)
    }

    pub fn deno(&mut self, deno: bool) -> Result<&mut Bindgen, Error> {
        if deno {
            self.switch_mode(OutputMode::Deno, "--target deno")?;
            self.encode_into(EncodeInto::Always);
        }
        Ok(self)
    }

    pub fn module(&mut self, source_phase: bool) -> Result<&mut Bindgen, Error> {
        if source_phase {
            self.switch_mode(OutputMode::Module, "--target module")?;
        }
        Ok(self)
    }

    pub fn no_modules_global(&mut self, name: &str) -> Result<&mut Bindgen, Error> {
        if !wasm_bindgen_shared::identifier::is_valid_ident(name) {
            bail!("`--no-modules-global` must be a valid JS identifier, got `{name}`");
        }
        match &mut self.mode {
            OutputMode::NoModules { global } => *global = name.to_string(),
            _ => bail!("can only specify `--no-modules-global` with `--target no-modules`"),
        }
        Ok(self)
    }

    pub fn debug(&mut self, debug: bool) -> &mut Bindgen {
        self.debug = debug;
        self
    }

    pub fn typescript(&mut self, typescript: bool) -> &mut Bindgen {
        self.typescript = typescript;
        self
    }

    pub fn omit_imports(&mut self, omit_imports: bool) -> &mut Bindgen {
        self.omit_imports = omit_imports;
        self
    }

    pub fn demangle(&mut self, demangle: bool) -> &mut Bindgen {
        self.demangle = demangle;
        self
    }

    pub fn keep_lld_exports(&mut self, keep_lld_exports: bool) -> &mut Bindgen {
        self.keep_lld_exports = keep_lld_exports;
        self
    }

    /// Exports the instance's exports as `__wasm`, as `debug` also does.
    pub fn export_wasm(&mut self, export_wasm: bool) -> &mut Bindgen {
        self.export_wasm = export_wasm;
        self
    }

    pub fn keep_debug(&mut self, keep_debug: bool) -> &mut Bindgen {
        self.keep_debug = keep_debug;
        self
    }

    pub fn split_debug_info(&mut self, split: bool) -> &mut Bindgen {
        self.split_debug_info = split;
        self
    }

    pub fn debug_info_url(&mut self, url: &str) -> &mut Bindgen {
        self.debug_info_url = Some(url.to_string());
        self
    }

    /// Writes a source map of the Wasm file, built from its DWARF, with the
    /// scopes of inlined calls. The Wasm file keeps its DWARF only with
    /// `keep_debug` or `split_debug_info`.
    ///
    /// Only [`Output::emit`] writes the map. A module emitted another way,
    /// such as with `emit_wasm` on [`Output::wasm_mut`], gets no map, and no
    /// DWARF unless `keep_debug` or `split_debug_info` is set.
    pub fn source_map(&mut self, source_map: bool) -> &mut Bindgen {
        self.source_map = source_map;
        self
    }

    pub fn source_map_url(&mut self, url: &str) -> &mut Bindgen {
        self.source_map_url = Some(url.to_string());
        self
    }

    /// With `source_map`, also describes each function's parameters and
    /// variables in the map's scopes, with the expressions that read their
    /// values in a paused frame, so Chrome's developer tools can show them.
    /// Only full DWARF (`debug = 2`) describes variables, and they make the
    /// map larger. It applies when the input is parsed, so not to a module
    /// given to [`Bindgen::input_module`].
    pub fn source_map_variables(&mut self, source_map_variables: bool) -> &mut Bindgen {
        self.source_map_variables = source_map_variables;
        self
    }

    pub fn remove_name_section(&mut self, remove: bool) -> &mut Bindgen {
        self.remove_name_section = remove;
        self
    }

    pub fn remove_producers_section(&mut self, remove: bool) -> &mut Bindgen {
        self.remove_producers_section = remove;
        self
    }

    pub fn emit_start(&mut self, emit: bool) -> &mut Bindgen {
        self.emit_start = emit;
        self
    }

    pub fn encode_into(&mut self, mode: EncodeInto) -> &mut Bindgen {
        self.encode_into = mode;
        self
    }

    pub fn omit_default_module_path(&mut self, omit_default_module_path: bool) -> &mut Bindgen {
        self.omit_default_module_path = omit_default_module_path;
        self
    }

    pub fn ts_typed_array_buffers(&mut self, ts_typed_array_buffers: bool) -> &mut Bindgen {
        self.ts_typed_array_buffers = ts_typed_array_buffers;
        self
    }

    pub fn split_linked_modules(&mut self, split_linked_modules: bool) -> &mut Bindgen {
        self.split_linked_modules = split_linked_modules;
        self
    }

    /// Imports `static_string` constants as JS String Builtins string
    /// constants from `wasm:js/string-constants` instead of defining them in
    /// the JS glue.
    pub fn js_string_builtins(&mut self, js_string_builtins: bool) -> &mut Bindgen {
        self.js_string_builtins = js_string_builtins;
        self
    }

    /// Runs the function the module exports as `export` before anything else
    /// in its start sequence, once per instance, or once at build time with
    /// [`PreInitMode::Snapshot`] (see [`Bindgen::pre_init_mode`]). The function
    /// may only run Wasm code. A module without the export is unchanged.
    ///
    /// Called more than once, the functions run in the order they were named,
    /// before the ones the module lists in its `__wasm_bindgen_pre_init`
    /// section.
    pub fn pre_init_export(&mut self, export: &str) -> &mut Bindgen {
        if !self.pre_init_exports.iter().any(|e| e == export) {
            self.pre_init_exports.push(export.to_string());
        }
        self
    }

    /// How the pre-init functions run: those named with
    /// [`Bindgen::pre_init_export`] and those the module lists. With
    /// [`PreInitMode::Snapshot`] they run at build time and the module starts
    /// from the memory they left; a call to an import fails the build. With
    /// [`PreInitMode::Runtime`], the default, they run at instantiation, and a
    /// call to an import throws. `WASM_BINDGEN_PRE_INIT_SNAPSHOT` in the
    /// environment makes [`PreInitMode::Snapshot`] the default.
    ///
    /// An Emscripten build's snapshot is taken from emcc's output instead:
    /// its glue hands it to a hook, and [`write_pre_init_snapshot`] writes it
    /// into the module.
    pub fn pre_init_mode(&mut self, mode: PreInitMode) -> &mut Bindgen {
        self.pre_init_mode = mode;
        self
    }

    pub fn reset_state_function(&mut self, generate_reset_state: bool) -> &mut Bindgen {
        self.generate_reset_state = generate_reset_state;
        self
    }

    pub fn force_enable_abort_handler(&mut self, force_enable_abort_handler: bool) -> &mut Self {
        self.force_enable_abort_handler = force_enable_abort_handler;
        self
    }

    pub fn generate<P: AsRef<Path>>(&mut self, path: P) -> Result<(), Error> {
        self.generate_output()?.emit(path.as_ref())
    }

    pub fn stem(&self) -> Result<&str, Error> {
        Ok(match &self.input {
            Input::None => bail!("must have an input by now"),
            Input::Module(_, name) | Input::Bytes(_, name) => name,
            Input::Path(path) => match &self.out_name {
                Some(name) => name,
                None => path.file_stem().unwrap().to_str().unwrap(),
            },
        })
    }

    pub fn generate_output(&mut self) -> Result<Output, Error> {
        if self.debug_info_url.is_some() && !self.split_debug_info {
            bail!("cannot specify `debug_info_url` without `split_debug_info`");
        }
        if self.source_map_url.is_some() && !self.source_map {
            bail!("cannot specify `source_map_url` without `source_map`");
        }
        if self.source_map_variables && !self.source_map {
            bail!("cannot specify `source_map_variables` without `source_map`");
        }
        let mut module = match self.input {
            Input::None => bail!("must have an input by now"),
            Input::Module(ref mut m, _) => {
                let blank_module = Module::default();
                mem::replace(m, blank_module)
            }
            Input::Path(ref path) => {
                let bytes = std::fs::read(path)
                    .with_context(|| format!("failed reading '{}'", path.display()))?;
                self.module_from_bytes(&bytes).with_context(|| {
                    format!("failed getting Wasm module for '{}'", path.display())
                })?
            }
            Input::Bytes(ref bytes, _) => self
                .module_from_bytes(bytes)
                .context("failed getting Wasm module")?,
        };

        if module
            .customs
            .remove_raw("__wasm_bindgen_emscripten_marker")
            .is_some()
        {
            // Force the internal configuration to Emscripten mode.
            self.mode = OutputMode::Emscripten;
        }

        // Emitted by the runtime under `--cfg wasm_bindgen_unstable_jspi`:
        // JSPI goes through Emscripten's lifecycle hooks.
        let emscripten_jspi_hooks = module
            .customs
            .remove_raw("__wasm_bindgen_emscripten_jspi_marker")
            .is_some()
            && matches!(self.mode, OutputMode::Emscripten);

        let emscripten_panic_abort = module
            .customs
            .remove_raw("__wasm_bindgen_emscripten_panic_abort_marker")
            .is_some()
            && matches!(self.mode, OutputMode::Emscripten);

        // The pre-init exports a crate lists itself, which run after the ones
        // named with `--experimental-pre-init`.
        let listed_pre_init = transforms::pre_init::exports_from_section(&mut module)?;
        let mut pre_init_exports = self.pre_init_exports.clone();
        for export in &listed_pre_init {
            if !pre_init_exports.contains(export) {
                pre_init_exports.push(export.clone());
            }
        }

        // Enable reference type transformations if the module is already using
        // it. `strip = true` drops the `target_features` section, in which case
        // the runtime's externref intrinsics show it was built with reference
        // types.
        let has_target_features = module
            .customs
            .iter()
            .any(|(_, custom)| custom.name() == "target_features");
        let reference_types = if has_target_features {
            wasm_conventions::target_feature(&module, "reference-types").unwrap_or(false)
        } else if module
            .exports
            .iter()
            .any(|export| export.name == "__externref_table_alloc")
        {
            eprintln!(
                "warning: the `target_features` custom section is missing, likely due to \
                 `strip = true`, so wasm-bindgen cannot detect which Wasm features are \
                 enabled. Avoid `strip = true` and run `wasm-opt` on the wasm-bindgen \
                 output instead."
            );
            true
        } else {
            false
        };
        if reference_types {
            self.externref = true;
        }

        // Enable multivalue transformations if the module is already using it.
        if let Ok(true) = wasm_conventions::target_feature(&module, "multivalue") {
            self.multi_value = true;
        }

        // Check that no exported symbol is called "default" if we target web.
        if matches!(self.mode, OutputMode::Web)
            && module.exports.iter().any(|export| export.name == "default")
        {
            bail!("exported symbol \"default\" not allowed for --target web")
        }

        // Check that reset_state is only used with --target module, web, or node
        if self.generate_reset_state
            && !matches!(
                self.mode,
                OutputMode::Module | OutputMode::Web | OutputMode::Node { module: false }
            )
        {
            bail!("--experimental-reset-state-function is only supported for --target module, --target web, or --target nodejs")
        }

        let thread_count = if self.mode.emscripten() {
            // Emscripten owns multithreading bootstrap logic.
            None
        } else {
            transforms::threads::run(&mut module)
                .with_context(|| "failed to prepare module for threading")?
        };

        // If requested, turn all mangled symbols into prettier unmangled
        // symbols with the help of `rustc-demangle`.
        if self.demangle {
            demangle(&mut module);
        }
        if !self.keep_lld_exports && !self.mode.emscripten() {
            unexported_unused_lld_things(&mut module);
        }
        // Quick fix for https://github.com/wasm-bindgen/wasm-bindgen/pull/4931
        // which is likely a compiler bug
        {
            let exn_import = module.imports.iter().find_map(|impt| match impt.kind {
                walrus::ImportKind::Tag(id)
                    if impt.module == "env" && impt.name == "__cpp_exception" =>
                {
                    Some((impt, id))
                }
                _ => None,
            });
            if let Some((import, id)) = exn_import {
                let original_import_id = import.id();
                let tag = module.tags.get_mut(id);
                tag.kind = walrus::TagKind::Local;
                module.imports.delete(original_import_id);
                module.exports.add("__cpp_exception", tag.id);
            }

            // We're making quite a few changes, list ourselves as a producer.
            module
                .producers
                .add_processed_by("wasm-bindgen", &wasm_bindgen_shared::version());
        }
        // Parse and remove our custom section before executing descriptors.
        // That includes checking that the binary has the same schema version
        // as this version of the CLI, which is why we do it first - to make
        // sure that this binary was produced by a compatible version of the
        // wasm-bindgen macro before attempting to interpret our unstable
        // descriptor format. That way, we give a more helpful version mismatch
        // error instead of an unhelpful panic if an incompatible descriptor is
        // found.
        let mut storage = Vec::new();
        let programs =
            wit::extract_programs(&mut module, &mut storage).map_err(|err| match &self.input {
                Input::Path(path) => err.context(format!(
                    "failed to read wasm-bindgen data from '{}'",
                    path.display()
                )),
                _ => err,
            })?;

        // Learn about the type signatures of all wasm-bindgen imports and
        // exports by executing `__wbindgen_describe_*` functions. This'll
        // effectively move all the descriptor functions to their own custom
        // sections.
        descriptors::execute(&mut module)?;

        // Process the custom section we extracted earlier. In its stead insert
        // a forward-compatible Wasm interface types section as well as an
        // auxiliary section for all sorts of miscellaneous information and
        // features #[wasm_bindgen] supports that aren't covered by wasm
        // interface types.
        wit::process(self, &mut module, programs, thread_count)?;

        // Now that we've got type information from the webidl processing pass,
        // touch up the output of rustc to insert externref shims where necessary.
        // This is only done if the externref pass is enabled, which it's
        // currently off-by-default since `externref` is still in development in
        // engines.
        //
        // If the externref pass isn't necessary, then we blanket delete the
        // export of all our externref intrinsics which will get cleaned up in the
        // GC pass before JS generation.
        if self.externref {
            externref::process(&mut module)?;
        } else {
            let ids = module
                .exports
                .iter()
                .filter(|e| e.name.starts_with("__externref"))
                .map(|e| e.id())
                .collect::<Vec<_>>();
            for id in ids {
                module.exports.delete(id);
            }
            // Clean up element segments as well if they have holes in them
            // after some of our transformations, because non-externref engines
            // only support contiguous arrays of function references in element
            // segments.
            externref::force_contiguous_elements(&mut module)?;
        }

        // Using all of our metadata convert our module to a multi-value using
        // module if applicable.
        if self.multi_value {
            multivalue::run(&mut module)
                .context("failed to transform return pointers into multi-value Wasm")?;
        }

        // Detect the exception-handling version before the JSPI transform
        // runs: the JSPI suspending wrappers contain `try_table`s of their
        // own, which would otherwise reclassify a `panic=abort` module as
        // having full (unwinding) exception support.
        let eh_version =
            transforms::detect_exception_handling_version(&module, self.force_enable_abort_handler);

        // Instrument JSPI exports and suspending imports with the in-wasm
        // shadow-stack save/restore wrappers. This must run after the
        // externref/multi-value passes (which repoint export items) and
        // before the catch-wrapper pass, which then wraps *outside* the
        // suspending wrappers (via the repointed `implements` entries) so
        // that promise rejections are consumed innermost as data while
        // SuspendError misuse and rethrown exceptions still reach the
        // abort/catch machinery over a restored shadow stack. On emscripten
        // under `wasm_bindgen_unstable_jspi` the fibers belong to
        // emscripten's JSPI runtime, so the wrappers call its lifecycle hooks
        // instead and touch no stack state.
        let hooks = emscripten_jspi_hooks.then_some(eh_version);
        run_jspi_transform(&mut module, self.externref, hooks)?;

        // Generate Wasm catch wrappers for imports with #[wasm_bindgen(catch)].
        // This runs after externref processing so that we have access to the
        // externref table and allocation function.
        run_exception_handling_transforms(
            &mut module,
            eh_version,
            self.mode.emscripten(),
            emscripten_panic_abort,
        )?;

        // Make the pre-init function part of the start sequence, before the
        // JS generation decides how the start function is called.
        let mut pre_init_names = Default::default();
        let pre_init_plan = if pre_init_exports.is_empty() {
            None
        } else if thread_count.is_some() {
            bail!(
                "pre-init isn't supported with threads yet, but pre-init was asked for {}",
                transforms::pre_init::describe_requests(&self.pre_init_exports, &listed_pre_init)
            );
        } else if self.mode.emscripten() {
            // The snapshot is taken through the glue, which hands it to a
            // hook (`transforms::pre_init::emscripten`).
            pre_init_names = transforms::pre_init::wire_emscripten(&mut module, &pre_init_exports)?;
            None
        } else {
            let plan =
                transforms::pre_init::wire(&mut module, &pre_init_exports, self.pre_init_mode)?;
            if let Some(plan) = &plan {
                pre_init_names = plan.names().clone();
            }
            plan
        };
        // Take the snapshot before the GC and the JS generation, so that what
        // only the pre-init functions reached is gone from both.
        if let Some(plan) = pre_init_plan.filter(|p| p.takes_snapshot()) {
            let runner = transforms::pre_init::NodeRunner::find()?;
            transforms::pre_init::snapshot(&mut module, plan, &runner)?;
        }

        // We've done a whole bunch of transformations to the Wasm module, many
        // of which leave "garbage" lying around, so let's prune out all our
        // unnecessary things here.
        gc_module_and_adapters(&mut module);

        let stem = self.stem()?;

        // Now we execute the JS generation passes to actually emit JS/TypeScript/etc.
        let aux = module
            .customs
            .delete_typed::<wit::WasmBindgenAux>()
            .expect("aux section should be present");
        let adapters = module
            .customs
            .delete_typed::<wit::NonstandardWitSection>()
            .unwrap();
        let mut cx = js::Context::new(&mut module, self, &adapters, &aux)?;
        cx.pre_init_names = pre_init_names;
        cx.generate()?;
        let js::FinalizedOutput {
            js,
            ts,
            start,
            emscripten_extern_pre_js,
        } = cx.finalize(stem)?;
        let npm_dependencies = cx.npm_dependencies.clone();
        drop(cx);
        let generated = Generated {
            snippets: aux.snippets.clone(),
            local_modules: aux.local_modules.clone(),
            mode: self.mode.clone(),
            typescript: self.typescript,
            npm_dependencies,
            js,
            ts,
            start,
            emscripten_extern_pre_js,
        };

        Ok(Output {
            module,
            stem: stem.to_string(),
            split_debug_info: self.split_debug_info,
            debug_info_url: self.debug_info_url.clone(),
            source_map: self.source_map,
            source_map_url: self.source_map_url.clone(),
            generated,
        })
    }

    fn module_from_bytes(&self, bytes: &[u8]) -> Result<Module, Error> {
        walrus::ModuleConfig::new()
            // Skip validation of the module as LLVM's output is
            // generally already well-formed and so we won't gain much
            // from re-validating. Additionally LLVM's current output
            // for threads includes atomic instructions but doesn't
            // include shared memory, so it fails that part of
            // validation!
            .strict_validate(false)
            .generate_dwarf(self.keep_debug || self.split_debug_info)
            .generate_source_map(self.source_map)
            .source_map_variables(self.source_map_variables)
            .generate_name_section(!self.remove_name_section)
            .generate_producers_section(!self.remove_producers_section)
            .parse(bytes)
            .context("failed to parse input as wasm")
    }

    fn local_module_name(&self, module: &str) -> String {
        format!("./snippets/{module}")
    }

    fn inline_js_module_name(
        &self,
        unique_crate_identifier: &str,
        snippet_idx_in_crate: usize,
    ) -> String {
        format!("./snippets/{unique_crate_identifier}/inline{snippet_idx_in_crate}.js",)
    }
}

fn reset_indentation(s: &str) -> String {
    let mut indent: u32 = 0;
    let mut dst = String::new();

    fn is_doc_comment(line: &str) -> bool {
        line.starts_with("*")
    }

    static TAB: &str = "    ";

    for line in s.trim().lines() {
        let line = line.trim();

        // handle doc comments separately
        if is_doc_comment(line) {
            for _ in 0..indent {
                dst.push_str(TAB);
            }
            dst.push(' ');
            dst.push_str(line);
            dst.push('\n');
            continue;
        }

        if line.starts_with('}') {
            indent = indent.saturating_sub(1);
        }

        let extra = if line.starts_with(':') || line.starts_with('?') {
            1
        } else {
            0
        };
        if !line.is_empty() {
            for _ in 0..indent + extra {
                dst.push_str(TAB);
            }
            dst.push_str(line);
        }
        dst.push('\n');

        if line.ends_with('{') {
            indent += 1;
        }
    }
    dst
}

/// Since Rust will soon adopt v0 mangling as the default,
/// and the `rustc_demangle` crate doesn't output closure disambiguators,
/// duplicate symbols can appear. We handle this case manually.
///
/// issue: <https://github.com/wasm-bindgen/wasm-bindgen/issues/4820>
fn demangle(module: &mut Module) {
    let (lower, upper) = module.funcs.iter().size_hint();
    let mut counter: HashMap<String, i32> = HashMap::with_capacity(upper.unwrap_or(lower));

    let demangled: Vec<_> = module
        .funcs
        .par_iter()
        .map(|func| {
            let sym = rustc_demangle::try_demangle(func.name.as_deref()?).ok()?;
            Some(sym.to_string())
        })
        .collect();
    for (func, demangled) in module.funcs.iter_mut().zip(demangled) {
        let Some(demangled) = demangled else {
            continue;
        };
        match counter.entry(demangled) {
            Entry::Occupied(mut entry) => {
                func.name = Some(format!("{}[{}]", entry.key(), entry.get()));
                *entry.get_mut() += 1;
            }
            Entry::Vacant(entry) => {
                func.name = Some(entry.key().clone());
                entry.insert(1);
            }
        }
    }
}

impl OutputMode {
    fn uses_es_modules(&self) -> bool {
        matches!(
            self,
            OutputMode::Bundler { .. }
                | OutputMode::Web
                | OutputMode::Node { module: true }
                | OutputMode::Deno
                | OutputMode::Module
        )
    }

    fn nodejs(&self) -> bool {
        matches!(self, OutputMode::Node { .. })
    }

    fn no_modules(&self) -> bool {
        matches!(self, OutputMode::NoModules { .. })
    }

    fn bundler(&self) -> bool {
        matches!(self, OutputMode::Bundler { .. })
    }

    fn emscripten(&self) -> bool {
        matches!(self, OutputMode::Emscripten)
    }
}

/// Remove a number of internal exports that are synthesized by Rust's linker,
/// LLD. These exports aren't typically ever needed and just add extra space to
/// the binary.
fn unexported_unused_lld_things(module: &mut Module) {
    let mut to_remove = Vec::new();
    for export in module.exports.iter() {
        match export.name.as_str() {
            "__heap_base" | "__data_end" | "__indirect_function_table" => {
                to_remove.push(export.id());
            }
            _ => {}
        }
    }
    for id in to_remove {
        module.exports.delete(id);
    }
}

impl Output {
    pub fn js(&self) -> &str {
        &self.generated.js
    }

    pub fn ts(&self) -> Option<&str> {
        if self.generated.typescript {
            Some(&self.generated.ts)
        } else {
            None
        }
    }

    pub fn start(&self) -> Option<&String> {
        self.generated.start.as_ref()
    }

    pub fn snippets(&self) -> &BTreeMap<String, Vec<String>> {
        &self.generated.snippets
    }

    pub fn local_modules(&self) -> &HashMap<String, String> {
        &self.generated.local_modules
    }

    pub fn npm_dependencies(&self) -> &HashMap<String, (PathBuf, String)> {
        &self.generated.npm_dependencies
    }

    pub fn wasm(&self) -> &walrus::Module {
        &self.module
    }

    pub fn wasm_mut(&mut self) -> &mut walrus::Module {
        &mut self.module
    }

    pub fn emit(&mut self, out_dir: impl AsRef<Path>) -> Result<(), Error> {
        self._emit(out_dir.as_ref())
    }

    fn _emit(&mut self, out_dir: &Path) -> Result<(), Error> {
        let wasm_name = format!("{}_bg", self.stem);
        let wasm_path = out_dir.join(&wasm_name).with_extension("wasm");
        fs::create_dir_all(out_dir)?;

        let wasm_bytes = if self.source_map {
            let map_name = format!("{wasm_name}.wasm.map");
            let url = self.source_map_url.as_deref().unwrap_or(&map_name);
            let (wasm_bytes, map) = self.module.emit_wasm_with_source_map(url);
            let map = map.context("the module wasn't parsed with `generate_source_map`")?;
            // The mappings come from the line tables. `borrow` reads the
            // section's data without gimli's `Section` trait.
            let mut has_line_tables = false;
            let debug_line = &self.module.debug.dwarf.debug_line;
            debug_line.borrow(|data| has_line_tables = !data.is_empty());
            if !has_line_tables {
                eprintln!(
                    "warning: the source map `{map_name}` is empty because the Wasm file \
                     has no DWARF line tables. Set `debug` in the Cargo profile, for \
                     example `debug = \"limited\"`."
                );
            }
            let map_path = out_dir.join(&map_name);
            fs::write(&map_path, map)
                .with_context(|| format!("failed to write `{}`", map_path.display()))?;
            wasm_bytes
        } else {
            self.module.emit_wasm()
        };
        let wasm_bytes = if self.split_debug_info {
            let debug_name = format!("{wasm_name}.debug.wasm");
            let url = self.debug_info_url.as_deref().unwrap_or(&debug_name);
            let main_bytes = split_debug_info(&wasm_bytes, url)?;
            let debug_path = out_dir.join(&debug_name);
            fs::write(&debug_path, &wasm_bytes)
                .with_context(|| format!("failed to write `{}`", debug_path.display()))?;
            main_bytes
        } else {
            wasm_bytes
        };
        fs::write(&wasm_path, wasm_bytes)
            .with_context(|| format!("failed to write `{}`", wasm_path.display()))?;

        let gen = &self.generated;

        // Write out all local JS snippets to the final destination now that
        // we've collected them from all the programs.
        for (identifier, list) in gen.snippets.iter() {
            for (i, js) in list.iter().enumerate() {
                let name = format!("inline{i}.js");
                let path = out_dir.join("snippets").join(identifier).join(name);
                fs::create_dir_all(path.parent().unwrap())?;
                fs::write(&path, js)
                    .with_context(|| format!("failed to write `{}`", path.display()))?;
            }
        }

        for (path, contents) in gen.local_modules.iter() {
            let path = out_dir.join("snippets").join(path);
            fs::create_dir_all(path.parent().unwrap())?;
            fs::write(&path, contents)
                .with_context(|| format!("failed to write `{}`", path.display()))?;
        }

        let is_genmode_nodemodule = matches!(gen.mode, OutputMode::Node { module: true });
        if !gen.npm_dependencies.is_empty() || is_genmode_nodemodule {
            #[derive(serde::Serialize)]
            struct PackageJson<'a> {
                #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
                ty: Option<&'static str>,
                dependencies: BTreeMap<&'a str, &'a str>,
            }
            let pj = PackageJson {
                ty: is_genmode_nodemodule.then_some("module"),
                dependencies: gen
                    .npm_dependencies
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.1.as_str()))
                    .collect(),
            };
            let json = serde_json::to_string_pretty(&pj)?;
            fs::write(out_dir.join("package.json"), json)?;
        }

        // And now that we've got all our JS and TypeScript, actually write it
        // out to the filesystem.
        let extension = "js";

        fn write<P, C>(path: P, contents: C) -> Result<(), anyhow::Error>
        where
            P: AsRef<Path>,
            C: AsRef<[u8]>,
        {
            fs::write(&path, contents)
                .with_context(|| format!("failed to write `{}`", path.as_ref().display()))
        }

        let js_path = out_dir.join(&self.stem).with_extension(extension);
        if matches!(self.generated.mode, OutputMode::Emscripten) {
            let emscripten_js_path = out_dir.join("library_bindgen.js");
            write(&emscripten_js_path, reset_indentation(&gen.js))?;
            // When the user crate imports from an ESM module
            // (`#[wasm_bindgen(module = "...")]`), we emit those imports to a
            // sidecar `library_bindgen.extern-pre.js`. Consumers pass it to
            // emcc with `--extern-pre-js`, which prepends it before emcc's
            // modularize wrapper — ESM imports can only legally live there.
            // Skip writing when empty so consumers don't accidentally pick
            // up a stale file from a previous build.
            let extern_pre_js_path = out_dir.join("library_bindgen.extern-pre.js");
            if gen.emscripten_extern_pre_js.is_empty() {
                let _ = fs::remove_file(&extern_pre_js_path);
            } else {
                write(
                    &extern_pre_js_path,
                    reset_indentation(&gen.emscripten_extern_pre_js),
                )?;
            }
        } else {
            write(&js_path, reset_indentation(&gen.js))?;
        }

        if let Some(start) = &gen.start {
            let js_path = out_dir.join(wasm_name).with_extension(extension);
            write(&js_path, reset_indentation(start))?;
        }

        if gen.typescript {
            let ts_path = js_path.with_extension("d.ts");
            fs::write(&ts_path, reset_indentation(&gen.ts))
                .with_context(|| format!("failed to write `{}`", ts_path.display()))?;
        }

        if gen.typescript {
            let ts_path = wasm_path.with_extension("wasm.d.ts");
            let ts = wasm2es6js::typescript(&self.module)?;
            fs::write(&ts_path, reset_indentation(&ts))
                .with_context(|| format!("failed to write `{}`", ts_path.display()))?;
        }

        Ok(())
    }
}

/// Remove the `.debug_*` custom sections from an emitted Wasm module and
/// append an `external_debug_info` custom section that holds `url`.
///
/// Ref: https://github.com/WebAssembly/tool-conventions/blob/main/Debugging.md
fn split_debug_info(wasm: &[u8], url: &str) -> Result<Vec<u8>, Error> {
    let mut kept = Vec::new();
    let mut keep_from = 0;
    let mut section_start = 0;
    for payload in wasmparser::Parser::new(0).parse_all(wasm) {
        let payload = payload?;
        if let wasmparser::Payload::CustomSection(section) = &payload {
            if section.name().starts_with(".debug_") {
                kept.push(keep_from..section_start);
                keep_from = section.range().end;
            }
        }
        if let wasmparser::Payload::Version { range, .. } = &payload {
            section_start = range.end;
        } else if let Some((_, range)) = payload.as_section() {
            section_start = range.end;
        }
    }
    kept.push(keep_from..wasm.len());

    let mut contents = Vec::new();
    let name = "external_debug_info";
    leb128::write::unsigned(&mut contents, name.len() as u64)?;
    contents.extend_from_slice(name.as_bytes());
    leb128::write::unsigned(&mut contents, url.len() as u64)?;
    contents.extend_from_slice(url.as_bytes());

    let kept_len: usize = kept.iter().map(|range| range.len()).sum();
    let mut out = Vec::with_capacity(kept_len + contents.len() + 6);
    for range in kept {
        out.extend_from_slice(&wasm[range]);
    }
    out.push(0);
    leb128::write::unsigned(&mut out, contents.len() as u64)?;
    out.extend_from_slice(&contents);
    Ok(out)
}

/// Instrument `#[wasm_bindgen(jspi)]` exports and `#[wasm_bindgen(suspending)]`
/// imports with in-wasm shadow-stack management, or with emscripten's JSPI
/// lifecycle hooks when `hooks` is set. See `transforms::jspi`.
fn run_jspi_transform(
    module: &mut Module,
    externref: bool,
    hooks: Option<transforms::ExceptionHandlingVersion>,
) -> Result<(), Error> {
    let mut aux = module
        .customs
        .delete_typed::<wit::WasmBindgenAux>()
        .expect("aux section should exist");
    let mut wit = module
        .customs
        .delete_typed::<wit::NonstandardWitSection>()
        .expect("wit section should exist");

    let result = transforms::jspi::run(module, &mut aux, &mut wit, externref, hooks)
        .context("failed to instrument module for JSPI");

    module.customs.add(*wit);
    module.customs.add(*aux);

    result
}

/// Run the exception-handling transforms: catch wrappers for imports marked
/// `#[wasm_bindgen(catch)]`, then shadow stack restore wrappers for the exports
/// a panic can unwind out of.
///
/// They share a function so they share one EH detection. Re-detecting in
/// between would see `catch_handler`'s own `try_table`s and reclassify a
/// `panic=abort` module as `Modern`.
fn run_exception_handling_transforms(
    module: &mut Module,
    eh_version: transforms::ExceptionHandlingVersion,
    emscripten: bool,
    emscripten_panic_abort: bool,
) -> Result<(), Error> {
    log::debug!("Exception handling version: {eh_version:?}");

    if eh_version == transforms::ExceptionHandlingVersion::None {
        return Ok(());
    }

    // We need to temporarily remove the custom sections to avoid borrow issues
    let mut aux = module
        .customs
        .delete_typed::<wit::WasmBindgenAux>()
        .expect("aux section should exist");
    let wit = module
        .customs
        .delete_typed::<wit::NonstandardWitSection>()
        .expect("wit section should exist");

    log::debug!(
        "Running catch handler: imports_with_catch={}, externref_table={:?}, externref_alloc={:?}, exn_store={:?}",
        aux.imports_with_catch.len(),
        aux.externref_table,
        aux.externref_alloc,
        aux.exn_store
    );

    let result = transforms::catch_handler::run(
        module,
        &mut aux,
        &wit,
        eh_version,
        emscripten,
        emscripten_panic_abort,
    )
    .context("failed to generate catch wrappers");
    if result.is_ok() {
        transforms::export_sp_restore::run(module, &wit, eh_version);
    }

    // Re-add the custom sections
    module.customs.add(*wit);
    module.customs.add(*aux);

    result
}

fn gc_module_and_adapters(module: &mut Module) {
    loop {
        // Fist up, cleanup the native Wasm module. Note that roots can come
        // from custom sections, namely our Wasm interface types custom section
        // as well as the aux section.
        walrus::passes::gc::run(module);

        // ... and afterwards we can delete any `implements` directives for any
        // imports that have been deleted.
        let imports_remaining = module
            .imports
            .iter()
            .map(|i| i.id())
            .collect::<HashSet<_>>();
        let mut section = module
            .customs
            .delete_typed::<wit::NonstandardWitSection>()
            .unwrap();
        section
            .implements
            .retain(|pair| imports_remaining.contains(&pair.0));

        // ... and after we delete the `implements` directive we try to
        // delete some adapters themselves. If a deleted adapter was the only
        // user of some Wasm items, the GC may now be able to delete those
        // items, so run it again. Otherwise the GC roots have not changed,
        // and another run would delete nothing.
        let may_have_unrooted_items = section.gc();
        module.customs.add(*section);
        if !may_have_unrooted_items {
            break;
        }
    }
}

/// Returns a sorted iterator over a hash map, sorted based on key.
///
/// The intention of this API is to be used whenever the iteration order of a
/// `HashMap` might affect the generated JS bindings. We want to ensure that the
/// generated output is deterministic and we do so by ensuring that iteration of
/// hash maps is consistently sorted.
fn sorted_iter<K, V>(map: &HashMap<K, V>) -> impl Iterator<Item = (&K, &V)>
where
    K: Ord,
{
    let mut pairs = map.iter().collect::<Vec<_>>();
    pairs.sort_by_key(|(k, _)| *k);
    pairs.into_iter()
}

#[cfg(test)]
mod tests {
    use walrus::{FunctionBuilder, Module};

    #[test]
    fn demangle_adds_suffixes_in_function_order() {
        const MANGLED: &str = "_ZN3foo3bar17h0123456789abcdefE";
        const DEMANGLED: &str = "foo::bar::h0123456789abcdef";
        let mut module = Module::default();
        // Enough functions that the names can be demangled on more than one
        // thread.
        for i in 0..100 {
            let id =
                FunctionBuilder::new(&mut module.types, &[], &[]).finish(vec![], &mut module.funcs);
            let name = if i % 7 == 0 { "not_mangled" } else { MANGLED };
            module.funcs.get_mut(id).name = Some(name.to_string());
        }

        super::demangle(&mut module);

        let mut seen = 0;
        for (i, func) in module.funcs.iter().enumerate() {
            let expected = if i % 7 == 0 {
                "not_mangled".to_string()
            } else {
                seen += 1;
                match seen {
                    1 => DEMANGLED.to_string(),
                    n => format!("{DEMANGLED}[{}]", n - 1),
                }
            };
            assert_eq!(func.name.as_deref(), Some(expected.as_str()));
        }
    }
}
