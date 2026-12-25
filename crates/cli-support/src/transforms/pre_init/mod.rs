//! Pre-initialization: run a module's initialization function once at build
//! time and keep the state it leaves, in the spirit of Wizer.
//!
//! The function is named by an export (`Bindgen::pre_init`), or several are,
//! which then run in the order they were named. [`wire`] makes them part of
//! the module's start sequence:
//!
//! ```text
//! start:
//!     call $__wbindgen_pre_init
//!     call $previous_start
//!
//! __wbindgen_pre_init:
//!     call $pre_init_0; check the mutable globals are unchanged
//!     call $pre_init_1; check ...
//! ```
//!
//! so it always runs at the same point: before wasm-bindgen's own start work
//! (the externref table, `#[wasm_bindgen(start)]` functions), on every
//! instantiation, including the ones `__wbg_reset_state` makes.
//!
//! With [`PreInitMode::Snapshot`], [`snapshot`] then runs the functions with
//! a [`PreInitRunner`], before the JS is generated, and writes the memory they
//! left back into the module as its data segments. The module's start
//! function is then the one it had before, so the functions, and the code and
//! imports only they reached, are gone from both the module and its JS.
//!
//! A snapshot keeps only the memory, so the functions mustn't change
//! anything else: every mutable global, and the size of every table, must be
//! as it was when one returns. The generated code checks that itself, so the
//! check holds in code optimized after wasm-bindgen too. The mutable globals
//! in these modules are the stack pointer and its bounds, which a function
//! restores before it returns.
//!
//! The function may only run Wasm code. Before the snapshot there's no JS to
//! answer an import, so a call to one fails the build. With
//! [`PreInitMode::Runtime`] the same rule holds: every call to an imported
//! function traps while the function runs, so a module behaves the same way
//! whether or not its build could take the snapshot.
//!
//! A crate can also list the exports in a [`SECTION`] custom section, which
//! is how Emscripten builds get them: Emscripten's linker runs wasm-bindgen
//! with arguments of its own. There, [`wire_emscripten`] wires them for the
//! JS start sequence Emscripten has instead of a start function, and the
//! snapshot is a step on the linker's final output.

mod node;

pub use node::NodeRunner;

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{bail, Context, Error};
use walrus::ir::{Call, ReturnCall, Value, VisitorMut};
use walrus::{
    ConstExpr, DataKind, ExportItem, FunctionBuilder, FunctionId, FunctionKind, GlobalId, MemoryId,
    Module, TableId, ValType,
};

/// The function that runs the pre-init functions, and the export the
/// snapshot runner calls it through.
pub const RUN_EXPORT: &str = "__wbindgen_pre_init";
/// The export the snapshot runner reads the memory through.
pub const MEMORY_EXPORT: &str = "__wbindgen_pre_init_memory";

/// The custom section a crate lists its pre-init exports in, each name
/// followed by a NUL byte. The linker joins the entries of every crate.
pub const SECTION: &str = "__wasm_bindgen_pre_init";
/// The import the module calls when a pre-init function breaks a rule, with
/// the 1-based position of the function in [`PreInitNames::functions`] and
/// what it did: `0` when it was about to call JavaScript, or the 1-based
/// position in [`PreInitNames::checked`] of what it changed. The JS glue
/// throws from it, naming both.
pub const ERROR_IMPORT: &str = "__wbindgen_pre_init_error";

/// How `Bindgen::pre_init` handles the function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreInitMode {
    /// Run it at build time and keep the state it leaves.
    Snapshot,
    /// Run it in the start function on every instantiation.
    Runtime,
}

/// The names [`ERROR_IMPORT`]'s arguments refer to, for the JS that answers
/// it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PreInitNames {
    /// The pre-init exports, in the order they run.
    pub functions: Vec<String>,
    /// What's checked to be unchanged when a function returns: each mutable
    /// global and the size of each table, described for a message.
    pub checked: Vec<String>,
}

impl PreInitNames {
    /// A JS expression for the message of a call to [`ERROR_IMPORT`] with
    /// the arguments `f` and `g`.
    pub fn error_message_js(&self) -> String {
        let functions = serde_json::to_string(&self.functions).expect("strings serialize");
        let checked = serde_json::to_string(&self.checked).expect("strings serialize");
        format!(
            "`pre-init: ${{{functions}[f - 1]}} ` + (g === 0 ? `called JavaScript, but pre-init \
             runs before the module starts, so it may only run Wasm code` : `changed \
             ${{{checked}[g - 1]}}, but pre-init may only change memory, the only state a \
             snapshot keeps`)"
        )
    }
}

/// What [`wire`] added, for [`snapshot`] to use and remove.
pub struct PreInitPlan {
    memory: MemoryId,
    mode: PreInitMode,
    /// The guarded call, and the start function that calls it and then
    /// the module's previous start function, if it had one.
    run: FunctionId,
    start: FunctionId,
    previous_start: Option<FunctionId>,
    names: PreInitNames,
}

impl PreInitPlan {
    /// Whether [`snapshot`] has to run.
    pub fn takes_snapshot(&self) -> bool {
        self.mode == PreInitMode::Snapshot
    }

    /// What the JS answering [`ERROR_IMPORT`] needs.
    pub fn names(&self) -> &PreInitNames {
        &self.names
    }
}

/// What a [`PreInitRunner`] runs.
pub struct PreInitRun<'a> {
    /// The module, with [`RUN_EXPORT`] and [`MEMORY_EXPORT`], and no start
    /// function.
    pub wasm: &'a [u8],
    /// What the [`ERROR_IMPORT`] it imports names.
    pub names: &'a PreInitNames,
}

/// The state the functions left.
pub struct PreInitState {
    pub memory: Vec<u8>,
}

/// Runs [`RUN_EXPORT`] on an instance of a module and returns the state it
/// left. A runner must fail when the module calls any imported function: an
/// import's result can't be kept in a snapshot. [`ERROR_IMPORT`] fails with
/// the message [`PreInitNames::error_message_js`] describes.
pub trait PreInitRunner {
    fn run(&self, run: &PreInitRun) -> Result<PreInitState, Error>;
}

/// Makes the functions of `exports` part of the start sequence, called in
/// that order. Exports the module doesn't have are skipped; returns `None`
/// when it has none of them, and changes nothing then.
pub fn wire<S: AsRef<str>>(
    module: &mut Module,
    exports: &[S],
    mode: PreInitMode,
) -> Result<Option<PreInitPlan>, Error> {
    let (funcs, export_ids) = pre_init_functions(module, exports)?;
    if funcs.is_empty() {
        return Ok(None);
    }
    let functions = export_ids
        .iter()
        .map(|&id| module.exports.get(id).name.clone())
        .collect();
    let memory = single_local_memory(module)?;
    if module
        .data
        .iter()
        .any(|d| matches!(d.kind, DataKind::Passive))
    {
        bail!(
            "pre-init: the module has passive data segments (`memory.init`), which a snapshot \
             can't keep"
        );
    }

    // The functions are reached through the start function from now on.
    for id in export_ids {
        module.exports.delete(id);
    }

    let checked = checked_state(module)?;
    let names = PreInitNames {
        functions,
        checked: checked.iter().map(|c| c.1.clone()).collect(),
    };
    // At instantiation, a call to an import is rejected while the functions
    // run. A snapshot runner rejects them itself.
    let in_pre_init = (mode == PreInitMode::Runtime).then(|| {
        module
            .globals
            .add_local(ValType::I32, true, false, ConstExpr::Value(Value::I32(0)))
    });
    let imports = module
        .funcs
        .iter()
        .filter(|f| matches!(f.kind, FunctionKind::Import(_)))
        .map(|f| f.id())
        .collect();
    let error = add_error_import(module);
    let run = build_run(module, &funcs, in_pre_init, error, &checked);

    // start: call $run; call $previous_start
    let previous = module.start.take();
    let mut builder = FunctionBuilder::new(&mut module.types, &[], &[]);
    builder.name("__wbindgen_pre_init_start".to_string());
    builder.func_body().call(run);
    if let Some(previous) = previous {
        builder.func_body().call(previous);
    }
    let start = builder.finish(Vec::new(), &mut module.funcs);
    module.start = Some(start);

    if let Some(flag) = in_pre_init {
        guard_imports_while(module, flag, run, imports, error);
    }

    let plan = PreInitPlan {
        memory,
        mode,
        run,
        start,
        previous_start: previous,
        names,
    };
    Ok(Some(plan))
}

/// The functions of `exports`, in that order, and their exports. Exports the
/// module doesn't have are skipped.
fn pre_init_functions<S: AsRef<str>>(
    module: &Module,
    exports: &[S],
) -> Result<(Vec<FunctionId>, Vec<walrus::ExportId>), Error> {
    let adapted = module
        .customs
        .get_typed::<crate::wit::NonstandardWitSection>()
        .map(|wit| {
            wit.exports
                .iter()
                .map(|(id, _)| *id)
                .collect::<BTreeSet<_>>()
        })
        .unwrap_or_default();
    let mut funcs = Vec::new();
    let mut export_ids = Vec::new();
    for export in exports {
        let export = export.as_ref();
        let Some(user_export) = module.exports.iter().find(|e| e.name == export) else {
            continue;
        };
        // A `#[wasm_bindgen]` function is exported through generated JS,
        // which would still call the export this removes.
        if adapted.contains(&user_export.id()) {
            bail!(
                "pre-init: `{export}` is a `#[wasm_bindgen]` export; the pre-init function must \
                 be a plain export such as `#[no_mangle] pub extern \"C\" fn {export}()`"
            );
        }
        let ExportItem::Function(func) = user_export.item else {
            bail!("pre-init: the export `{export}` isn't a function");
        };
        let ty = module.types.get(module.funcs.get(func).ty());
        if !ty.params().is_empty() || !ty.results().is_empty() {
            bail!("pre-init: `{export}` must take no arguments and return nothing");
        }
        export_ids.push(user_export.id());
        funcs.push(func);
    }
    Ok((funcs, export_ids))
}

/// Removes the [`SECTION`] sections and returns the exports they list, in
/// byte order of their names: the order the functions run in.
pub fn exports_from_section(module: &mut Module) -> Result<Vec<String>, Error> {
    let mut names = BTreeSet::new();
    while let Some(raw) = module.customs.remove_raw(SECTION) {
        for name in raw.data.split(|&b| b == 0).filter(|n| !n.is_empty()) {
            let name = std::str::from_utf8(name)
                .with_context(|| format!("pre-init: the `{SECTION}` section isn't UTF-8"))?;
            names.insert(name.to_string());
        }
    }
    Ok(names.into_iter().collect())
}

/// The exports pre-init was asked to run, `named` with
/// `--experimental-pre-init` and `listed` in [`SECTION`], for an error that
/// says where each request came from.
pub fn describe_requests(named: &[String], listed: &[String]) -> String {
    let list = |names: &[String]| {
        names
            .iter()
            .map(|n| format!("`{n}`"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut requests = Vec::new();
    if !named.is_empty() {
        requests.push(format!("{} (--experimental-pre-init)", list(named)));
    }
    if !listed.is_empty() {
        requests.push(format!(
            "{} (listed in the `{SECTION}` section by a crate the module links)",
            list(listed)
        ));
    }
    requests.join(" and ")
}

/// Wires the functions of `exports` for Emscripten, whose start sequence is
/// JS: its glue calls wasm-bindgen's start export from an init callback,
/// before its own runtime (the file system, static constructors) is set up.
/// The functions run from [`RUN_EXPORT`], which the same callback calls
/// first, and which runs them in that order:
///
/// ```text
/// __wbindgen_pre_init:
///     in_pre_init = 1; call $pre_init_0; check the mutable globals
///     in_pre_init = 2; call $pre_init_1; check ...
///     in_pre_init = 0
/// ```
///
/// While they run, each call to one of wasm-bindgen's imports calls
/// [`ERROR_IMPORT`] first, which aborts naming the function: only Wasm code
/// may run. The C
/// runtime's imports (heap growth, clocks) are left alone. The snapshot, a
/// step on Emscripten's final output, answers them with Emscripten's own JS
/// and keeps the state only if it's reproducible; it then empties
/// [`RUN_EXPORT`], so nothing writes `in_pre_init` and an optimizer folds the
/// checks away. Returns the names [`ERROR_IMPORT`]'s JS needs, which are
/// empty when the module has none of the exports.
pub fn wire_emscripten<S: AsRef<str>>(
    module: &mut Module,
    exports: &[S],
) -> Result<PreInitNames, Error> {
    let (funcs, export_ids) = pre_init_functions(module, exports)?;
    if funcs.is_empty() {
        return Ok(PreInitNames::default());
    }
    let checked = checked_state(module)?;
    let names = PreInitNames {
        functions: export_ids
            .iter()
            .map(|&id| module.exports.get(id).name.clone())
            .collect(),
        checked: checked.iter().map(|c| c.1.clone()).collect(),
    };
    for id in export_ids {
        module.exports.delete(id);
    }
    let bindgen_imports = module
        .customs
        .get_typed::<crate::wit::NonstandardWitSection>()
        .map(|wit| {
            wit.implements
                .iter()
                .map(|(_, f, _)| *f)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let in_pre_init =
        module
            .globals
            .add_local(ValType::I32, true, false, ConstExpr::Value(Value::I32(0)));
    let error = add_error_import(module);
    let run = build_run(module, &funcs, Some(in_pre_init), error, &checked);
    module.exports.add(RUN_EXPORT, run);

    guard_imports_while(module, in_pre_init, run, bindgen_imports, error);
    Ok(names)
}

/// What [`build_run`] checks is unchanged after each function.
#[derive(Clone, Copy)]
enum Checked {
    Global(GlobalId, ValType),
    TableSize(TableId),
}

impl Checked {
    /// The type its value is compared as, and the instructions that push
    /// it.
    fn push(self, body: &mut walrus::InstrSeqBuilder) -> ValType {
        use walrus::ir::UnaryOp;
        match self {
            Checked::Global(global, ty) => {
                body.global_get(global);
                // Compared as bits, so a NaN that stays the same isn't a
                // change.
                match ty {
                    ValType::F32 => {
                        body.unop(UnaryOp::I32ReinterpretF32);
                        ValType::I32
                    }
                    ValType::F64 => {
                        body.unop(UnaryOp::I64ReinterpretF64);
                        ValType::I64
                    }
                    ty => ty,
                }
            }
            Checked::TableSize(table) => {
                body.table_size(table);
                ValType::I32
            }
        }
    }
}

/// The function that calls `funcs` in order, as [`RUN_EXPORT`]. With `flag`,
/// it holds the running function's 1-based position while it runs. After
/// each function it compares what's `checked` with its value before the
/// first, and calls `error` with the function and the first that changed:
///
/// ```text
/// saved_0 = global.get $g_0; ...
/// [flag = 1;] call $func_0
/// if global.get $g_0 != saved_0 { call $error(1, 1); unreachable } ...
/// ...
/// [flag = 0]
/// ```
fn build_run(
    module: &mut Module,
    funcs: &[FunctionId],
    flag: Option<GlobalId>,
    error: FunctionId,
    checked: &[(Checked, String)],
) -> FunctionId {
    use walrus::ir::BinaryOp;
    let mut builder = FunctionBuilder::new(&mut module.types, &[], &[]);
    builder.name(RUN_EXPORT.to_string());
    let mut body = builder.func_body();
    let mut saved = Vec::new();
    for &(what, _) in checked {
        let ty = what.push(&mut body);
        let local = module.locals.add(ty);
        body.local_set(local);
        saved.push((local, ty));
    }
    for (index, &func) in funcs.iter().enumerate() {
        let position = index as i32 + 1;
        if let Some(flag) = flag {
            body.i32_const(position).global_set(flag);
        }
        body.call(func);
        for (k, (&(what, _), &(local, ty))) in checked.iter().zip(&saved).enumerate() {
            what.push(&mut body);
            body.local_get(local)
                .binop(if ty == ValType::I64 {
                    BinaryOp::I64Ne
                } else {
                    BinaryOp::I32Ne
                })
                .if_else(
                    None,
                    |then| {
                        then.i32_const(position)
                            .i32_const(k as i32 + 1)
                            .call(error)
                            .unreachable();
                    },
                    |_| {},
                );
        }
    }
    if let Some(flag) = flag {
        body.i32_const(0).global_set(flag);
    }
    builder.finish(Vec::new(), &mut module.funcs)
}

/// What [`build_run`] checks, described for a message: the module's mutable
/// globals and the size of its tables. A table can't be set from Wasm
/// without growing it first unless the code has `table.set`, which nothing
/// compiled from Rust or C emits to change a table's functions.
fn checked_state(module: &Module) -> Result<Vec<(Checked, String)>, Error> {
    let mut checked = Vec::new();
    for (i, global) in module.globals.iter().filter(|g| g.mutable).enumerate() {
        if !matches!(
            global.ty,
            ValType::I32 | ValType::I64 | ValType::F32 | ValType::F64
        ) {
            bail!(
                "pre-init: the module has a mutable {:?} global, which pre-init can't check is \
                 left unchanged",
                global.ty
            );
        }
        let name = global.name.clone().unwrap_or_else(|| format!("#{i}"));
        checked.push((
            Checked::Global(global.id(), global.ty),
            format!("the global {name}"),
        ));
    }
    for (i, table) in module.tables.iter().enumerate() {
        let name = table.name.clone().unwrap_or_else(|| format!("#{i}"));
        checked.push((
            Checked::TableSize(table.id()),
            format!("the size of the table {name}"),
        ));
    }
    Ok(checked)
}

/// Adds [`ERROR_IMPORT`], which takes the function's position and what it
/// did.
fn add_error_import(module: &mut Module) -> FunctionId {
    let ty = module.types.add(&[ValType::I32, ValType::I32], &[]);
    let (error, _) = module.add_import_func(crate::PLACEHOLDER_MODULE, ERROR_IMPORT, ty);
    module.funcs.get_mut(error).name = Some(ERROR_IMPORT.to_string());
    error
}

/// The module's memory, which must be its only one and not imported or shared.
fn single_local_memory(module: &Module) -> Result<MemoryId, Error> {
    let mut memories = module.memories.iter();
    let (Some(memory), None) = (memories.next(), memories.next()) else {
        bail!("pre-init: the module must have exactly one memory");
    };
    if memory.import.is_some() || memory.shared || memory.memory64 {
        bail!("pre-init: the module's memory is imported, shared or 64-bit, which isn't supported");
    }
    Ok(memory.id())
}

/// Points every call to one of the imported functions `imports` at a wrapper
/// that, while `flag` holds a function's position, calls [`ERROR_IMPORT`]
/// with it instead, so the calls a snapshot can't make are rejected. The
/// calls `run` makes itself are left alone: it only calls the functions.
fn guard_imports_while(
    module: &mut Module,
    flag: GlobalId,
    run: FunctionId,
    imports: Vec<FunctionId>,
    error: FunctionId,
) {
    let mut wrappers = BTreeMap::new();
    for import in imports {
        let ty = module.funcs.get(import).ty();
        let name = module.funcs.get(import).name.clone();
        let (params, results) = {
            let ty = module.types.get(ty);
            (ty.params().to_vec(), ty.results().to_vec())
        };
        let args = params
            .iter()
            .map(|&p| module.locals.add(p))
            .collect::<Vec<_>>();
        let mut builder = FunctionBuilder::new(&mut module.types, &params, &results);
        // The name shows in the stack trace of the trap.
        builder.name(format!(
            "pre-init called an import ({})",
            name.as_deref().unwrap_or("unnamed")
        ));
        let mut body = builder.func_body();
        body.global_get(flag).if_else(
            None,
            |then| {
                then.global_get(flag).i32_const(0).call(error).unreachable();
            },
            |_| {},
        );
        for &arg in &args {
            body.local_get(arg);
        }
        body.call(import);
        let wrapper = builder.finish(args, &mut module.funcs);
        wrappers.insert(import, wrapper);
    }
    let skip = wrappers
        .values()
        .copied()
        .chain([run])
        .collect::<BTreeSet<_>>();
    struct Redirect<'a>(&'a BTreeMap<FunctionId, FunctionId>);
    impl VisitorMut for Redirect<'_> {
        fn visit_call_mut(&mut self, instr: &mut Call) {
            if let Some(&wrapper) = self.0.get(&instr.func) {
                instr.func = wrapper;
            }
        }
        fn visit_return_call_mut(&mut self, instr: &mut ReturnCall) {
            if let Some(&wrapper) = self.0.get(&instr.func) {
                instr.func = wrapper;
            }
        }
    }
    for (id, func) in module.funcs.iter_local_mut() {
        if skip.contains(&id) {
            continue;
        }
        let entry = func.entry_block();
        walrus::ir::dfs_pre_order_mut(&mut Redirect(&wrappers), func, entry);
    }
}

/// A segment for each run of non-zero bytes can pass V8's limit of 100,000
/// data segments, so runs separated by a few zero bytes are joined until at
/// most this many are left.
const MAX_DATA_SEGMENTS: usize = 10_000;
/// Runs closer than this are always joined: a segment's header costs about as
/// many bytes as the zeros between them.
const MIN_GAP: usize = 8;
const PAGE: usize = 65536;

/// Runs the functions on the module, before its JS is generated, and writes
/// the state they left back into it, then removes what [`wire`] added.
pub fn snapshot(
    module: &mut Module,
    plan: PreInitPlan,
    runner: &dyn PreInitRunner,
) -> Result<(), Error> {
    // The runner reaches the guarded call, the memory and the mutable globals
    // through exports that only exist in the module it's given, so neither
    // the generated types nor the GC ever see them. It's given no start
    // function: the runner calls the guarded call itself, and the rest of the
    // start sequence calls the JS that the snapshot comes before.
    let temporary_exports = [
        module.exports.add(RUN_EXPORT, plan.run),
        module.exports.add(MEMORY_EXPORT, plan.memory),
    ];
    let start = module.start.take();
    // wasm-bindgen's own sections are only encoded with the JS.
    let wit = module
        .customs
        .delete_typed::<crate::wit::NonstandardWitSection>();
    let aux = module.customs.delete_typed::<crate::wit::WasmBindgenAux>();
    let wasm = module.emit_wasm();
    if let Some(wit) = wit {
        module.customs.add(*wit);
    }
    if let Some(aux) = aux {
        module.customs.add(*aux);
    }
    module.start = start;
    for id in temporary_exports {
        module.exports.delete(id);
    }
    let state = runner
        .run(&PreInitRun {
            wasm: &wasm,
            names: &plan.names,
        })
        .map_err(|e| describe_imports(module, e))
        .context("pre-init failed")?;
    if state.memory.len() % PAGE != 0 {
        bail!("pre-init: the runner returned a malformed state");
    }

    let ids = module.data.iter().map(|d| d.id()).collect::<Vec<_>>();
    for id in ids {
        module.data.delete(id);
    }
    for memory in module.memories.iter_mut() {
        memory.data_segments.clear();
    }
    for (offset, bytes) in segments(&state.memory) {
        let id = module.data.add(
            DataKind::Active {
                memory: plan.memory,
                offset: ConstExpr::Value(Value::I32(offset as i32)),
            },
            bytes.to_vec(),
        );
        module
            .memories
            .get_mut(plan.memory)
            .data_segments
            .insert(id);
    }
    let memory = module.memories.get_mut(plan.memory);
    memory.initial = memory.initial.max((state.memory.len() / PAGE) as u64);

    // The functions' work is in the snapshot, so the module's start function
    // is the one it had before. Unless something else calls them, the
    // functions and everything only they reached are now unreachable and the
    // GC removes them, before the JS is generated.
    debug_assert_eq!(module.start, Some(plan.start));
    module.start = plan.previous_start;
    walrus::passes::gc::run(module);
    Ok(())
}

/// Adds the debug name of each import the runner's error names, since the
/// import names wasm-bindgen gives are generic.
fn describe_imports(module: &Module, error: Error) -> Error {
    let message = error.to_string();
    let named = module
        .imports
        .iter()
        .filter(|i| message.contains(&format!("{}.{}", i.module, i.name)))
        .filter_map(|i| match i.kind {
            walrus::ImportKind::Function(f) => module.funcs.get(f).name.clone(),
            _ => None,
        })
        .collect::<Vec<_>>();
    if named.is_empty() {
        error
    } else {
        error.context(format!("the import is {}", named.join(", ")))
    }
}

/// The non-zero runs of `memory` as `(offset, bytes)`, joined across small
/// gaps until there are at most [`MAX_DATA_SEGMENTS`].
fn segments(memory: &[u8]) -> Vec<(usize, &[u8])> {
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < memory.len() {
        if memory[i] == 0 {
            i += 1;
            continue;
        }
        let start = i;
        while i < memory.len() && memory[i] != 0 {
            i += 1;
        }
        match runs.last_mut() {
            Some(last) if start - last.1 < MIN_GAP => last.1 = i,
            _ => runs.push((start, i)),
        }
    }
    // Join the closest runs until few enough are left.
    if runs.len() > MAX_DATA_SEGMENTS {
        let mut gaps = runs.windows(2).map(|w| w[1].0 - w[0].1).collect::<Vec<_>>();
        gaps.sort_unstable();
        let limit = gaps[runs.len() - MAX_DATA_SEGMENTS - 1];
        let mut joined: Vec<(usize, usize)> = Vec::new();
        for run in runs {
            match joined.last_mut() {
                Some(last) if run.0 - last.1 <= limit => last.1 = run.1,
                _ => joined.push(run),
            }
        }
        runs = joined;
    }
    runs.into_iter()
        .map(|(start, end)| (start, &memory[start..end]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_join_small_gaps() {
        let mut memory = vec![0u8; 64];
        memory[1] = 1;
        memory[4] = 2;
        memory[30] = 3;
        let segs = segments(&memory);
        assert_eq!(segs, vec![(1, &memory[1..5]), (30, &memory[30..31])]);
    }

    #[test]
    fn segments_respect_the_limit() {
        let mut memory = vec![0u8; (MAX_DATA_SEGMENTS + 10) * 16];
        for i in 0..MAX_DATA_SEGMENTS + 10 {
            memory[i * 16] = 1;
        }
        assert!(segments(&memory).len() <= MAX_DATA_SEGMENTS);
    }

    fn wat_module(wat: &str) -> Module {
        crate::transforms::parse_wat(wat)
    }

    #[test]
    fn no_export_changes_nothing() {
        let mut module = wat_module(r#"(module (memory 1) (func $f) (export "f" (func $f)))"#);
        let before = module.emit_wasm();
        assert!(wire(&mut module, &["missing"], PreInitMode::Snapshot)
            .unwrap()
            .is_none());
        assert_eq!(module.emit_wasm(), before);
    }

    #[test]
    fn wires_before_the_previous_start() {
        let mut module = wat_module(
            r#"(module
                (memory 1)
                (func $init)
                (func $start)
                (start $start)
                (export "init" (func $init)))"#,
        );
        wire(&mut module, &["init"], PreInitMode::Runtime)
            .unwrap()
            .unwrap();
        assert!(module.exports.iter().all(|e| e.name != "init"));
        let text = wasmprinter::print_bytes(module.emit_wasm()).unwrap();
        assert!(text.contains("(start"), "{text}");
    }

    struct Fake;
    impl PreInitRunner for Fake {
        fn run(&self, _: &PreInitRun) -> Result<PreInitState, Error> {
            let mut memory = vec![0u8; PAGE];
            memory[100..104].copy_from_slice(b"wasm");
            Ok(PreInitState { memory })
        }
    }

    #[test]
    fn snapshot_writes_the_memory_only() {
        let mut module = wat_module(
            r#"(module
                (memory 1)
                (global $sp (mut i32) (i32.const 1024))
                (data (i32.const 8) "old")
                (func (export "sp") (result i32) global.get $sp)
                (func $init)
                (export "init" (func $init)))"#,
        );
        let plan = wire(&mut module, &["init"], PreInitMode::Snapshot)
            .unwrap()
            .unwrap();
        snapshot(&mut module, plan, &Fake).unwrap();
        let text = wasmprinter::print_bytes(module.emit_wasm()).unwrap();
        assert!(
            text.contains("(data (;0;) (i32.const 100) \"wasm\")"),
            "{text}"
        );
        assert!(!text.contains("old"), "{text}");
        assert!(
            !text.contains(RUN_EXPORT) || !text.contains("export \"__wbindgen_pre_init\""),
            "{text}"
        );
        // The global keeps its value: only the memory is written.
        assert!(text.contains("(mut i32) i32.const 1024)"), "{text}");
    }

    #[test]
    fn wire_exports_nothing_for_the_snapshot() {
        let mut module = wat_module(
            r#"(module
                (memory 1)
                (global $sp (mut i32) (i32.const 1024))
                (func $init)
                (export "init" (func $init)))"#,
        );
        wire(&mut module, &["init"], PreInitMode::Snapshot)
            .unwrap()
            .unwrap();
        // Without the snapshot the module goes on to the GC and the JS
        // generation as it is, so anything exported here would reach the
        // generated types or keep dead globals alive.
        let names = module
            .exports
            .iter()
            .map(|e| e.name.as_str())
            .collect::<Vec<_>>();
        assert!(names.is_empty(), "{names:?}");
    }

    /// A module whose init export stores `value` at address 64.
    fn storing(value: i32) -> Module {
        wat_module(&format!(
            r#"(module
                (memory 1)
                (func $init (i32.store (i32.const 64) (i32.const {value})))
                (export "init" (func $init)))"#
        ))
    }

    #[test]
    fn concurrent_node_snapshots_keep_their_own_memory() {
        let Some(runner) = node() else {
            return;
        };
        std::thread::scope(|scope| {
            let handles = (1..=8)
                .map(|value| {
                    let runner = &runner;
                    scope.spawn(move || {
                        let mut module = storing(value);
                        let plan = wire(&mut module, &["init"], PreInitMode::Snapshot)
                            .unwrap()
                            .unwrap();
                        snapshot(&mut module, plan, runner).unwrap();
                        let data = module
                            .data
                            .iter()
                            .find(|d| {
                                matches!(
                                    d.kind,
                                    DataKind::Active {
                                        offset: ConstExpr::Value(Value::I32(64)),
                                        ..
                                    }
                                )
                            })
                            .map(|d| d.value.clone());
                        (value, data)
                    })
                })
                .collect::<Vec<_>>();
            for handle in handles {
                let (value, data) = handle.join().unwrap();
                let mut expected = value.to_le_bytes().to_vec();
                while expected.last() == Some(&0) {
                    expected.pop();
                }
                assert_eq!(data, Some(expected), "module {value}");
            }
        });
    }

    /// The Node runner, or `None` when there's no Node to run.
    fn node() -> Option<NodeRunner> {
        let node = std::env::var_os("NODE_BIN").unwrap_or_else(|| "node".into());
        if std::process::Command::new(node)
            .arg("--version")
            .output()
            .is_err()
        {
            eprintln!("skipping: no node");
            return None;
        }
        NodeRunner::find().ok()
    }

    fn snapshot_error(wat: &str) -> String {
        let mut module = wat_module(wat);
        let plan = wire(&mut module, &["init"], PreInitMode::Snapshot)
            .unwrap()
            .unwrap();
        format!(
            "{:?}",
            snapshot(&mut module, plan, &node().unwrap()).unwrap_err()
        )
    }

    #[test]
    fn a_changed_global_fails_the_snapshot() {
        if node().is_none() {
            return;
        }
        let error = snapshot_error(
            r#"(module
                (memory 1)
                (global $counter (mut i32) (i32.const 0))
                (func $init (global.set $counter (i32.const 1)))
                (export "init" (func $init)))"#,
        );
        assert!(
            error.contains(
                "pre-init: init changed the global counter, but pre-init may only change memory"
            ),
            "{error}"
        );
    }

    #[test]
    fn a_grown_table_fails_the_snapshot() {
        if node().is_none() {
            return;
        }
        let error = snapshot_error(
            r#"(module
                (memory 1)
                (table $funcs 1 funcref)
                (func $init (drop (table.grow $funcs (ref.null func) (i32.const 1))))
                (export "init" (func $init)))"#,
        );
        assert!(
            error.contains("pre-init: init changed the size of the table funcs"),
            "{error}"
        );
    }

    #[test]
    fn a_restored_global_passes() {
        let Some(runner) = node() else {
            return;
        };
        let mut module = wat_module(
            r#"(module
                (memory 1)
                (global $sp (mut i32) (i32.const 1024))
                (func $init
                    (global.set $sp (i32.const 512))
                    (i32.store (i32.const 64) (i32.const 7))
                    (global.set $sp (i32.const 1024)))
                (export "init" (func $init)))"#,
        );
        let plan = wire(&mut module, &["init"], PreInitMode::Snapshot)
            .unwrap()
            .unwrap();
        snapshot(&mut module, plan, &runner).unwrap();
        let text = wasmprinter::print_bytes(module.emit_wasm()).unwrap();
        assert!(text.contains("(i32.const 64) \"\\07\")"), "{text}");
    }

    #[test]
    fn snapshot_drops_the_init_only_code() {
        let mut module = wat_module(
            r#"(module
                (memory 1)
                (func $init call $helper)
                (func $helper)
                (func $shared)
                (func $start call $shared)
                (func $used call $shared)
                (start $start)
                (export "init" (func $init))
                (export "used" (func $used)))"#,
        );
        let plan = wire(&mut module, &["init"], PreInitMode::Snapshot)
            .unwrap()
            .unwrap();
        snapshot(&mut module, plan, &Fake).unwrap();
        let text = wasmprinter::print_bytes(module.emit_wasm()).unwrap();
        assert!(!text.contains("$init"), "{text}");
        assert!(!text.contains("$helper"), "{text}");
        assert!(!text.contains("__wbindgen_pre_init (type"), "{text}");
        assert!(text.contains("$start"), "{text}");
        assert!(text.contains("$shared"), "{text}");
        assert!(text.contains("(start"), "{text}");
    }

    #[test]
    fn calls_several_exports_in_order() {
        let mut module = wat_module(
            r#"(module
                (memory 1)
                (func $a)
                (func $b)
                (func $c)
                (export "a" (func $a))
                (export "b" (func $b))
                (export "c" (func $c)))"#,
        );
        wire(&mut module, &["c", "missing", "a"], PreInitMode::Runtime)
            .unwrap()
            .unwrap();
        assert!(module
            .exports
            .iter()
            .all(|e| e.name != "a" && e.name != "c"));
        assert!(module.exports.iter().any(|e| e.name == "b"));
        let text = wasmprinter::print_bytes(module.emit_wasm()).unwrap();
        let run = text
            .split("(func $__wbindgen_pre_init ")
            .nth(1)
            .expect("the guarded call");
        let (c, a) = (run.find("call $c").unwrap(), run.find("call $a").unwrap());
        assert!(c < a, "{text}");
        assert!(!run[..run.find("(func").unwrap_or(run.len())].contains("call $b"));
    }

    #[test]
    fn runtime_imports_report_the_running_function() {
        let mut module = wat_module(
            r#"(module
                (import "env" "js" (func $js))
                (memory 1)
                (func $a call $js)
                (func $b)
                (export "a" (func $a))
                (export "b" (func $b)))"#,
        );
        let plan = wire(&mut module, &["b", "a"], PreInitMode::Runtime)
            .unwrap()
            .unwrap();
        assert_eq!(plan.names().functions, ["b", "a"]);
        let text = wasmprinter::print_bytes(module.emit_wasm()).unwrap();
        assert!(
            text.contains(&format!(
                "(import \"{}\" \"{ERROR_IMPORT}\" (func",
                crate::PLACEHOLDER_MODULE
            )),
            "{text}"
        );
        let a = text.split("(func $a").nth(1).unwrap();
        assert!(
            !a[..a.find("\n  (").unwrap()].contains("call $js\n"),
            "{text}"
        );
    }

    #[test]
    fn exports_from_section_reads_every_section_in_run_order() {
        let mut module = wat_module("(module)");
        for data in [&b"b\0a\0"[..], b"a\0", b"__x$c\0"] {
            module.customs.add(walrus::RawCustomSection {
                name: SECTION.to_string(),
                data: data.to_vec(),
            });
        }
        let names = exports_from_section(&mut module).unwrap();
        assert_eq!(names, ["__x$c", "a", "b"]);
        assert!(module.customs.remove_raw(SECTION).is_none());
    }

    #[test]
    fn wire_emscripten_numbers_the_functions_it_runs() {
        let mut module = wat_module(
            r#"(module
                (memory 1)
                (func $a)
                (func $b)
                (export "a" (func $a))
                (export "b" (func $b)))"#,
        );
        let names = wire_emscripten(&mut module, &["b", "missing", "a"]).unwrap();
        assert_eq!(names.functions, ["b", "a"]);
        assert!(module
            .exports
            .iter()
            .all(|e| e.name != "a" && e.name != "b"));
        let text = wasmprinter::print_bytes(module.emit_wasm()).unwrap();
        assert!(
            text.contains(&format!(
                "(import \"{}\" \"{ERROR_IMPORT}\" (func",
                crate::PLACEHOLDER_MODULE
            )),
            "{text}"
        );
        let run = text
            .split(&format!("(func ${RUN_EXPORT} "))
            .nth(1)
            .expect("the run function");
        let run = &run[..run.find("\n  (").unwrap_or(run.len())];
        let order = [
            "i32.const 1",
            "call $b",
            "i32.const 2",
            "call $a",
            "i32.const 0",
        ]
        .map(|op| run.find(op).unwrap_or_else(|| panic!("{op} in {run}")));
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{run}");
    }

    #[test]
    fn wire_emscripten_without_the_exports_changes_nothing() {
        let mut module = wat_module(r#"(module (memory 1) (func $f) (export "f" (func $f)))"#);
        let before = module.emit_wasm();
        assert_eq!(
            wire_emscripten(&mut module, &["missing"]).unwrap(),
            PreInitNames::default()
        );
        assert_eq!(module.emit_wasm(), before);
    }

    #[test]
    fn guarded_imports_report_the_running_function() {
        let mut module = wat_module(
            r#"(module
                (import "env" "js" (func $js (param i32)))
                (import "env" "report" (func $report (param i32 i32)))
                (global $flag (mut i32) (i32.const 0))
                (func $run)
                (func $user (export "user") i32.const 5 call $js))"#,
        );
        let import = |name: &str| {
            module
                .imports
                .iter()
                .find_map(|i| match i.kind {
                    walrus::ImportKind::Function(f) if i.name == name => Some(f),
                    _ => None,
                })
                .unwrap()
        };
        let (js, report) = (import("js"), import("report"));
        let flag = module.globals.iter().next().unwrap().id();
        let run = module.funcs.by_name("run").unwrap();
        guard_imports_while(&mut module, flag, run, vec![js], report);
        let text = wasmprinter::print_bytes(module.emit_wasm()).unwrap();
        let user = text.split("(func $user").nth(1).unwrap();
        assert!(
            !user[..user.find("\n  (").unwrap()].contains("call $js"),
            "{text}"
        );
        let wrapper = text
            .split("(func $\"pre-init called an import (js)\"")
            .nth(1)
            .unwrap();
        let wrapper = &wrapper[..wrapper.find("\n  (").unwrap_or(wrapper.len())];
        let order = [
            "global.get $flag",
            "if",
            "global.get $flag",
            "i32.const 0",
            "call $report",
            "unreachable",
            "call $js",
        ]
        .iter()
        .scan(0, |at, op| {
            let found = wrapper[*at..].find(op).map(|i| *at + i);
            if let Some(i) = found {
                *at = i + op.len();
            }
            Some(found)
        })
        .collect::<Vec<_>>();
        assert!(order.iter().all(Option::is_some), "{wrapper}");
    }

    #[test]
    fn describe_requests_says_where_each_came_from() {
        let named = vec!["init".to_string()];
        let listed = vec!["__dep_pre_init".to_string(), "__other".to_string()];
        assert_eq!(
            describe_requests(&named, &listed),
            "`init` (--experimental-pre-init) and `__dep_pre_init`, `__other` (listed in the \
             `__wasm_bindgen_pre_init` section by a crate the module links)"
        );
        assert_eq!(
            describe_requests(&[], &listed),
            "`__dep_pre_init`, `__other` (listed in the `__wasm_bindgen_pre_init` section by a \
             crate the module links)"
        );
    }
}
