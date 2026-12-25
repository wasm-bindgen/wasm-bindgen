use anyhow::{bail, Context, Error};
use clap::{Parser, ValueEnum};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use wasm_bindgen_cli_support::{Bindgen, EncodeInto, Output};

#[derive(Debug, Clone, ValueEnum)]
#[clap(rename_all = "kebab-case")]
enum Target {
    Bundler,
    Web,
    Nodejs,
    NoModules,
    Deno,
    ExperimentalNodejsModule,
    Module,
}

#[derive(Debug, Parser)]
#[command(
    name = "wasm-bindgen",
    version,
    about,
    after_help = "Additional documentation: https://wasm-bindgen.github.io/wasm-bindgen/reference/cli.html"
)]
struct Args {
    input: PathBuf,
    #[arg(
        long,
        value_name = "TARGET",
        value_enum,
        default_value_t = Target::Bundler,
        help = "What type of output to generate",
        group = "target-group"
    )]
    target: Target,
    #[arg(
        long,
        value_name = "DIR",
        help = "Output directory",
        required_unless_present = "pre_init_write_snapshot"
    )]
    out_dir: Option<PathBuf>,
    #[arg(
        long,
        help = "Hint that JS should only be compatible with a browser",
        group = "target-group"
    )]
    browser: bool,
    #[arg(long, help = "Don't emit a *.d.ts file", conflicts_with = "typescript")]
    no_typescript: bool,
    #[arg(long, help = "Don't emit imports in generated JavaScript")]
    omit_imports: bool,
    #[arg(
        long,
        value_name = "VAR",
        help = "Set a custom output filename (Without extension. Defaults to crate name)"
    )]
    out_name: Option<String>,
    #[arg(long, help = "Include otherwise-extraneous debug checks in output")]
    debug: bool,
    #[arg(long, help = "Don't demangle Rust symbol names")]
    no_demangle: bool,
    #[arg(
        long,
        value_name = "VAR",
        help = "Name of the global variable to initialize"
    )]
    no_modules_global: Option<String>,
    #[arg(long, help = "Remove the debugging `name` section of the file")]
    remove_name_section: bool,
    #[arg(long, help = "Remove the telemetry `producers` section")]
    remove_producers_section: bool,
    #[arg(long, help = "Keep exports synthesized by LLD")]
    keep_lld_exports: bool,
    #[arg(long, help = "Keep debug sections in Wasm files")]
    keep_debug: bool,
    #[arg(
        long,
        help = "Write DWARF debug info to a separate `*_bg.debug.wasm` file (implies `--keep-debug`)"
    )]
    split_debug_info: bool,
    #[arg(
        long,
        value_name = "URL",
        requires = "split_debug_info",
        help = "URL of the split debug info file, recorded in the main Wasm file\n\
                (defaults to the file name of the debug info file)"
    )]
    debug_info_url: Option<String>,
    #[arg(
        long,
        help = "Write a source map of the Wasm file to `*_bg.wasm.map`, built from its DWARF\n\
                (the Wasm file keeps its DWARF only with `--keep-debug` or `--split-debug-info`)"
    )]
    source_map: bool,
    #[arg(
        long,
        value_name = "URL",
        requires = "source_map",
        help = "URL of the source map, recorded in the Wasm file\n\
                (defaults to the file name of the source map)"
    )]
    source_map_url: Option<String>,
    #[arg(
        long,
        requires = "source_map",
        help = "Also describe each function's parameters and variables in the source map's\n\
                scopes, so Chrome's developer tools can show them (needs full DWARF, `debug = 2`)"
    )]
    source_map_variables: bool,
    #[arg(
        long,
        value_name = "MODE",
        help = "Whether or not to use TextEncoder#encodeInto",
        value_parser = ["test", "always", "never"]
    )]
    encode_into: Option<String>,
    #[arg(
        long,
        help = "Don't add WebAssembly fallback imports in generated JavaScript"
    )]
    omit_default_module_path: bool,
    #[arg(
        long,
        help = "Split linked modules out into their own files. Recommended if possible.\n\
                If a bundler is used, it needs to be set up accordingly."
    )]
    split_linked_modules: bool,
    #[arg(
        long,
        help = "Import `static_string` constants as JS String Builtins string constants\n\
                from `wasm:js/string-constants`. Requires a host with the\n\
                `importedStringConstants` compile option or the ESM integration."
    )]
    js_string_builtins: bool,
    #[arg(
        long,
        help = "Emit `Uint8Array<ArrayBuffer>`-style generic typed array return types\n\
                in generated TypeScript. Requires TypeScript 5.7 or later."
    )]
    ts_typed_array_buffers: bool,
    #[arg(
        long = "experimental-reset-state-function",
        help = "Generate __wbg_reset_state function for Wasm reinitialization (experimental)"
    )]
    generate_reset_state: bool,
    #[arg(
        long = "experimental-pre-init",
        value_name = "EXPORT",
        help = "Run the function the module exports as EXPORT once, before anything else in \
                its start sequence (experimental). Repeat it to run several functions, in \
                order; the exports a crate lists in a `__wasm_bindgen_pre_init` section run \
                after them"
    )]
    pre_init: Vec<String>,
    #[arg(
        long = "experimental-pre-init-snapshot",
        help = "Run the pre-init functions at build time, in Node, and keep the memory they \
                leave, instead of running them on every instantiation (experimental)"
    )]
    pre_init_snapshot: bool,
    #[arg(
        long = "experimental-pre-init-write-snapshot",
        value_name = "SNAPSHOT",
        help = "Write SNAPSHOT, which an Emscripten build's glue handed its pre-init snapshot \
                hook, into the module emcc built (the input), in place, instead of generating \
                bindings (experimental)"
    )]
    pre_init_write_snapshot: Option<PathBuf>,
    #[arg(
        long = "experimental-pre-init-source-map",
        value_name = "MAP",
        requires = "pre_init_write_snapshot",
        help = "The input's source map, which --experimental-pre-init-write-snapshot updates in \
                place"
    )]
    pre_init_source_map: Option<PathBuf>,
    #[arg(
        long = "force-enable-abort-handler",
        help = "Enable abort handler even if building with panic=abort. Does nothing when panic=unwind."
    )]
    force_enable_abort_handler: bool,
    // The options below are deprecated. They're still parsed for backwards compatibility,
    // but we don't want to show them in `--help` to avoid distracting users.
    #[arg(long, hide = true)]
    #[deprecated(note = "implied default, only `--no-typescript` is needed")]
    typescript: bool,
    #[arg(long, hide = true, group = "target-group")]
    #[deprecated(note = "use `Args::target` instead")]
    nodejs: bool,
    #[arg(long, hide = true, group = "target-group")]
    #[deprecated(note = "use `Args::target` instead")]
    web: bool,
    #[arg(long, hide = true, group = "target-group")]
    #[deprecated(note = "use `Args::target` instead")]
    no_modules: bool,
    #[arg(long, hide = true)]
    #[deprecated(note = "runtime-detected")]
    #[allow(dead_code)]
    weak_refs: bool,
    #[arg(long, hide = true)]
    #[deprecated(note = "automatically inferred from the Wasm features")]
    reference_types: bool,
}

pub fn run_cli_with_args<I, T>(args: I) -> anyhow::Result<()>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    run_cli(args).map(drop)
}

/// Runs the CLI and returns its output, already written, so that the
/// `wasm-bindgen` binary can decide not to free it.
#[doc(hidden)]
pub fn run_cli<I, T>(args: I) -> anyhow::Result<Option<Output>>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let args = match Args::try_parse_from(args) {
        Ok(a) => a,
        Err(e) => match e.kind() {
            // Passing --version and --help should not result in a failure.
            clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion => {
                print!("{e}");
                return Ok(None);
            }
            _ => bail!(e),
        },
    };
    if let Some(snapshot) = &args.pre_init_write_snapshot {
        write_pre_init_snapshot(&args.input, snapshot, args.pre_init_source_map.as_deref())?;
        return Ok(None);
    }
    rmain(&args).map(Some)
}

fn write_pre_init_snapshot(
    input: &Path,
    snapshot: &Path,
    source_map: Option<&Path>,
) -> Result<(), Error> {
    let read = |path: &Path| {
        std::fs::read(path).with_context(|| format!("failed to read {}", path.display()))
    };
    let map = source_map
        .map(|path| {
            std::fs::read_to_string(path)
                .with_context(|| format!("failed to read {}", path.display()))
        })
        .transpose()?;
    let (wasm, map) = wasm_bindgen_cli_support::write_pre_init_snapshot(
        &read(input)?,
        &read(snapshot)?,
        map.as_deref(),
    )?;
    std::fs::write(input, wasm).with_context(|| format!("failed to write {}", input.display()))?;
    if let (Some(path), Some(map)) = (source_map, map) {
        std::fs::write(path, map).with_context(|| format!("failed to write {}", path.display()))?;
    }
    Ok(())
}

fn rmain(args: &Args) -> Result<Output, Error> {
    let mut b = Bindgen::new();
    match &args.target {
        Target::Bundler => b.bundler(true)?,
        Target::Web => b.web(true)?,
        Target::NoModules => b.no_modules(true)?,
        Target::Nodejs => b.nodejs(true)?,
        Target::Deno => b.deno(true)?,
        Target::ExperimentalNodejsModule => b.nodejs_module(true)?,
        Target::Module => b.module(true)?,
    };
    #[allow(deprecated)]
    b.input_path(&args.input)
        .nodejs(args.nodejs)?
        .web(args.web)?
        .browser(args.browser)?
        .no_modules(args.no_modules)?
        .debug(args.debug)
        .demangle(!args.no_demangle)
        .keep_lld_exports(args.keep_lld_exports)
        .keep_debug(args.keep_debug)
        .split_debug_info(args.split_debug_info)
        .source_map(args.source_map)
        .source_map_variables(args.source_map_variables)
        .remove_name_section(args.remove_name_section)
        .remove_producers_section(args.remove_producers_section)
        .typescript(!args.no_typescript)
        .omit_imports(args.omit_imports)
        .omit_default_module_path(args.omit_default_module_path)
        .split_linked_modules(args.split_linked_modules)
        .js_string_builtins(args.js_string_builtins)
        .ts_typed_array_buffers(args.ts_typed_array_buffers)
        .reference_types(args.reference_types)
        .reset_state_function(args.generate_reset_state)
        .force_enable_abort_handler(args.force_enable_abort_handler);

    for export in &args.pre_init {
        b.pre_init_export(export);
    }
    if args.pre_init_snapshot {
        b.pre_init_mode(wasm_bindgen_cli_support::PreInitMode::Snapshot);
    }
    if let Some(ref url) = args.debug_info_url {
        b.debug_info_url(url);
    }
    if let Some(ref url) = args.source_map_url {
        b.source_map_url(url);
    }
    if let Some(ref name) = args.no_modules_global {
        b.no_modules_global(name)?;
    }
    if let Some(ref name) = args.out_name {
        b.out_name(name);
    }

    if let Some(mode) = &args.encode_into {
        let mode = match mode.as_str() {
            "test" => EncodeInto::Test,
            "always" => EncodeInto::Always,
            "never" => EncodeInto::Never,
            // clap guarantees
            _ => unreachable!(),
        };
        b.encode_into(mode);
    }

    let mut output = b.generate_output()?;
    output.emit(args.out_dir.as_ref().expect("clap requires --out-dir"))?;
    Ok(output)
}
