//! The pre-init snapshot of an Emscripten build.
//!
//! Emscripten's linker runs wasm-bindgen before it optimizes the module and
//! writes the glue, so the snapshot can only be taken from what it outputs:
//! by running the glue, which answers the imports of Emscripten's C runtime
//! (heap growth, clocks) itself. wasm-bindgen's part of that is in two places,
//! and a build tool only has to provide the host that runs the glue and
//! decide whether the result is reproducible:
//!
//! - With [`PreInitMode::Snapshot`] (`WASM_BINDGEN_PRE_INIT_SNAPSHOT` set
//!   when emcc runs wasm-bindgen), the glue of a build with pre-init
//!   functions looks for a function at
//!   `globalThis[Symbol.for("wasm-bindgen.pre-init-snapshot")]` right after
//!   the functions ran, while it initializes the module. If one is there, it's
//!   called with the snapshot, a `Uint8Array`, and the glue starts nothing
//!   else (no `__wbindgen_start`); a host usually throws from it to stop. At
//!   run time nothing is there and the glue goes on as usual.
//! - [`write_snapshot`] (`wasm-bindgen --experimental-pre-init-write-snapshot`)
//!   writes the snapshot into the module emcc built, so instances start from
//!   the memory it holds and the functions don't run again.
//!
//! The snapshot is the memory, after a header with the index of the function
//! the glue called to run the pre-init functions, which [`write_snapshot`]
//! empties. The glue reads that index from the export it calls, so it holds
//! whatever names and order emcc's optimizations left. Nothing else needs
//! keeping: the function checks that every mutable global and the size of
//! every table are as they were (see [`super::wire_emscripten`]).
//!
//! [`PreInitMode::Snapshot`]: super::PreInitMode::Snapshot

use anyhow::{anyhow, bail, Context, Error};
use wasmparser::{Parser, Payload, TypeRef};

/// The `Symbol.for` key of the function the glue hands the snapshot to.
pub const SNAPSHOT_HOOK: &str = "wasm-bindgen.pre-init-snapshot";

/// The snapshot's header: [`MAGIC`], [`VERSION`] and the index of the
/// function to empty, each four bytes, little-endian.
const MAGIC: &[u8; 4] = b"wbpi";
const VERSION: u32 = 1;
const HEADER: usize = 12;
const PAGE: usize = 65536;

const MEMORY_SECTION: u8 = 5;
const CODE_SECTION: u8 = 10;
const DATA_SECTION: u8 = 11;
const DATA_COUNT_SECTION: u8 = 12;

/// The JS that hands the snapshot to the hook, if there is one, after `run`,
/// the glue's binding of the function that ran the pre-init functions, did.
/// It returns from the function it's in when it does, so nothing else runs.
pub fn hook_js(run: &str) -> String {
    format!(
        "const __wbg_pre_init_hook = globalThis[Symbol.for({hook})];
        if (__wbg_pre_init_hook) {{
            const index = Number({run}.name);
            if (!Number.isInteger(index)) {{
                throw new Error('pre-init: the export that ran the pre-init functions has no index');
            }}
            const memory = new Uint8Array(wasmMemory.buffer);
            const snapshot = new Uint8Array({HEADER} + memory.length);
            const header = new DataView(snapshot.buffer);
            snapshot.set({magic});
            header.setUint32(4, {VERSION}, true);
            header.setUint32(8, index, true);
            snapshot.set(memory, {HEADER});
            __wbg_pre_init_hook(snapshot);
            return;
        }}",
        hook = serde_json::to_string(SNAPSHOT_HOOK).unwrap(),
        magic = serde_json::to_string(MAGIC).unwrap(),
    )
}

/// What [`write_snapshot`] needs to know about a module.
struct Module {
    /// Each function's type, as `(params, results)` counts.
    types: Vec<(usize, usize)>,
    functions: Vec<u32>,
    imported_functions: u32,
    memories: Vec<(bool, wasmparser::MemoryType)>,
    bodies: Vec<std::ops::Range<usize>>,
    has_data: bool,
    passive_data: bool,
}

impl Module {
    fn parse(wasm: &[u8]) -> Result<Module, Error> {
        let mut module = Module {
            types: Vec::new(),
            functions: Vec::new(),
            imported_functions: 0,
            memories: Vec::new(),
            bodies: Vec::new(),
            has_data: false,
            passive_data: false,
        };
        let mut func_types = Vec::new();
        for payload in Parser::new(0).parse_all(wasm) {
            match payload? {
                Payload::TypeSection(reader) => {
                    for ty in reader.into_iter_err_on_gc_types() {
                        let ty = ty?;
                        func_types.push((ty.params().len(), ty.results().len()));
                    }
                }
                Payload::ImportSection(reader) => {
                    for import in reader.into_imports() {
                        match import?.ty {
                            TypeRef::Func(ty) | TypeRef::FuncExact(ty) => {
                                module.imported_functions += 1;
                                module.functions.push(ty);
                            }
                            TypeRef::Memory(ty) => module.memories.push((true, ty)),
                            _ => {}
                        }
                    }
                }
                Payload::FunctionSection(reader) => {
                    for ty in reader {
                        module.functions.push(ty?);
                    }
                }
                Payload::MemorySection(reader) => {
                    for memory in reader {
                        module.memories.push((false, memory?));
                    }
                }
                Payload::CodeSectionEntry(body) => module.bodies.push(body.range()),
                Payload::DataSection(reader) => {
                    module.has_data = true;
                    for data in reader {
                        if matches!(data?.kind, wasmparser::DataKind::Passive) {
                            module.passive_data = true;
                        }
                    }
                }
                _ => {}
            }
        }
        module.types = func_types;
        Ok(module)
    }

    /// The body of the function the glue ran the pre-init functions with.
    fn run_body(&self, index: u32) -> Result<std::ops::Range<usize>, Error> {
        let not_it = || {
            anyhow!(
                "pre-init: function {index} of the module isn't the one that ran the pre-init \
                 functions; the snapshot is of another build"
            )
        };
        let ty = *self.functions.get(index as usize).ok_or_else(not_it)?;
        if self.types.get(ty as usize) != Some(&(0, 0)) {
            return Err(not_it());
        }
        index
            .checked_sub(self.imported_functions)
            .and_then(|i| self.bodies.get(i as usize))
            .cloned()
            .ok_or_else(not_it)
    }

    fn check_memory(&self) -> Result<(), Error> {
        let [(imported, ty)] = self.memories.as_slice() else {
            bail!("pre-init: the module must have exactly one memory");
        };
        if *imported || ty.shared || ty.memory64 || ty.page_size_log2.is_some() {
            bail!(
                "pre-init: the module's memory is imported, shared, 64-bit or has custom pages, \
                 which a snapshot doesn't support"
            );
        }
        if self.passive_data {
            bail!(
                "pre-init: the module has passive data segments (`memory.init`), which a \
                 snapshot can't keep"
            );
        }
        Ok(())
    }
}

/// Writes `snapshot`, which the glue of the Emscripten build `wasm` handed
/// its hook, into the module: its memory becomes the module's data, its
/// initial size grows to hold it, and the function that ran the pre-init
/// functions is emptied. The code keeps its bytes, but moves by as much as
/// the memory section grew, so `source_map`, the module's source map, is
/// moved with it. Returns the module and the map.
pub fn write_snapshot(
    wasm: &[u8],
    snapshot: &[u8],
    source_map: Option<&str>,
) -> Result<(Vec<u8>, Option<String>), Error> {
    if snapshot.len() < HEADER || &snapshot[..4] != MAGIC {
        bail!("pre-init: not a snapshot from wasm-bindgen's glue");
    }
    let version = u32::from_le_bytes(snapshot[4..8].try_into().unwrap());
    if version != VERSION {
        bail!(
            "pre-init: the snapshot is version {version}, but this wasm-bindgen writes version \
             {VERSION}: the glue and this wasm-bindgen must be the same version"
        );
    }
    let run = u32::from_le_bytes(snapshot[8..12].try_into().unwrap());
    let memory = &snapshot[HEADER..];
    if memory.is_empty() || !memory.len().is_multiple_of(PAGE) {
        bail!("pre-init: the snapshot's memory isn't a whole number of pages");
    }

    let module = Module::parse(wasm)?;
    module.check_memory()?;
    let mut emptied = wasm.to_vec();
    empty_function(&mut emptied[module.run_body(run)?]);

    let data = super::segments(memory);
    let pages = (memory.len() / PAGE) as u64;
    let out = rewrite(&emptied, |id, payload, out| match id {
        MEMORY_SECTION => {
            append_section(out, MEMORY_SECTION, &grown_memory(payload, pages)?);
            Ok(true)
        }
        DATA_COUNT_SECTION => {
            let mut count = Vec::new();
            leb128::write::unsigned(&mut count, data.len() as u64)?;
            append_section(out, DATA_COUNT_SECTION, &count);
            Ok(true)
        }
        DATA_SECTION => {
            append_section(out, DATA_SECTION, &data_section(&data)?);
            Ok(true)
        }
        CODE_SECTION if !module.has_data => {
            // The module had no data, so its data goes right after the code.
            append_section(out, CODE_SECTION, payload);
            append_section(out, DATA_SECTION, &data_section(&data)?);
            Ok(true)
        }
        _ => Ok(false),
    })?;

    let source_map = match source_map {
        Some(json) => {
            let shift = section_start(&out, CODE_SECTION)? as i64
                - section_start(wasm, CODE_SECTION)? as i64;
            Some(shift_source_map(json, shift)?)
        }
        None => None,
    };
    Ok((out, source_map))
}

/// Copies `wasm`, letting `section` write each non-custom section instead:
/// it gets the section's id and contents and returns whether it wrote
/// something in its place.
fn rewrite(
    wasm: &[u8],
    mut section: impl FnMut(u8, &[u8], &mut Vec<u8>) -> Result<bool, Error>,
) -> Result<Vec<u8>, Error> {
    let mut out = wasm[..8].to_vec();
    for (id, start, payload) in sections(wasm)? {
        let end = payload.end;
        if id == 0 || !section(id, &wasm[payload], &mut out)? {
            out.extend_from_slice(&wasm[start..end]);
        }
    }
    Ok(out)
}

/// Each section of `wasm`: its id, where it starts and its contents.
fn sections(wasm: &[u8]) -> Result<Vec<(u8, usize, std::ops::Range<usize>)>, Error> {
    if wasm.len() < 8 || &wasm[..4] != b"\0asm" {
        bail!("pre-init: not a Wasm module");
    }
    let mut sections = Vec::new();
    let mut pos = 8;
    while pos < wasm.len() {
        let start = pos;
        let id = wasm[pos];
        let mut rest = &wasm[pos + 1..];
        let size = leb128::read::unsigned(&mut rest).context("truncated Wasm section")? as usize;
        let contents = wasm.len() - rest.len();
        if rest.len() < size {
            bail!("truncated Wasm section");
        }
        sections.push((id, start, contents..contents + size));
        pos = contents + size;
    }
    Ok(sections)
}

fn section_start(wasm: &[u8], id: u8) -> Result<usize, Error> {
    sections(wasm)?
        .into_iter()
        .find(|s| s.0 == id)
        .map(|s| s.1)
        .ok_or_else(|| anyhow!("pre-init: the module has no section {id}"))
}

fn append_section(out: &mut Vec<u8>, id: u8, payload: &[u8]) {
    out.push(id);
    leb128::write::unsigned(out, payload.len() as u64).unwrap();
    out.extend_from_slice(payload);
}

/// The memory section `payload`, of one memory, with at least `pages`
/// initial pages.
fn grown_memory(payload: &[u8], pages: u64) -> Result<Vec<u8>, Error> {
    let reader = wasmparser::MemorySectionReader::new(wasmparser::BinaryReader::new(payload, 0))?;
    let memory = reader
        .into_iter()
        .next()
        .ok_or_else(|| anyhow!("no memory"))??;
    let initial = memory.initial.max(pages);
    if memory.maximum.is_some_and(|max| initial > max) {
        bail!("pre-init: the snapshot's memory is larger than the module's maximum");
    }
    let mut section = Vec::new();
    leb128::write::unsigned(&mut section, 1)?;
    section.push(u8::from(memory.maximum.is_some()));
    leb128::write::unsigned(&mut section, initial)?;
    if let Some(maximum) = memory.maximum {
        leb128::write::unsigned(&mut section, maximum)?;
    }
    Ok(section)
}

/// A data section of active segments in memory 0, one for each of
/// `segments`.
fn data_section(segments: &[(usize, &[u8])]) -> Result<Vec<u8>, Error> {
    let mut section = Vec::new();
    leb128::write::unsigned(&mut section, segments.len() as u64)?;
    for (offset, bytes) in segments {
        section.push(0);
        section.push(0x41); // i32.const
        leb128::write::signed(&mut section, *offset as i32 as i64)?;
        section.push(0x0b); // end
        leb128::write::unsigned(&mut section, bytes.len() as u64)?;
        section.extend_from_slice(bytes);
    }
    Ok(section)
}

/// Turns the function body `body` into one of the same size that does
/// nothing, so nothing after it moves: no locals, `nop`s, `end`.
fn empty_function(body: &mut [u8]) {
    let (first, rest) = body.split_first_mut().expect("a body has a byte");
    *first = 0;
    let (last, nops) = rest.split_last_mut().expect("a body has an end");
    nops.fill(0x01);
    *last = 0x0b;
}

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// The source map `json` of a module whose code moved by `shift` bytes. Wasm
/// maps have one generated line, whose columns are offsets in the module:
/// the first of `mappings`, and the start of each top-level generated range,
/// are absolute and the rest relative to them.
pub fn shift_source_map(json: &str, shift: i64) -> Result<String, Error> {
    if shift == 0 {
        return Ok(json.to_string());
    }
    let mut map: serde_json::Value = serde_json::from_str(json)?;
    if let Some(mappings) = map.get_mut("mappings") {
        let text = mappings.as_str().unwrap_or_default();
        if text.contains(';') {
            bail!("a Wasm source map has one line of mappings");
        }
        if !text.is_empty() {
            *mappings = shift_first(text, 0, true, shift)?.into();
        }
    }
    if let Some(ranges) = map.get_mut("ranges").and_then(|r| r.as_array_mut()) {
        for range in ranges.iter_mut() {
            let Some(text) = range.as_str().filter(|t| !t.is_empty()) else {
                continue;
            };
            // `E`, the range's flags, then its start.
            if !text.starts_with('E') {
                bail!("a generated range starts with `E`");
            }
            let mut pos = 1;
            read_vlq(text.as_bytes(), &mut pos)?;
            *range = shift_first(text, pos, false, shift)?.into();
        }
    }
    Ok(serde_json::to_string(&map)?)
}

fn read_vlq(s: &[u8], pos: &mut usize) -> Result<u64, Error> {
    let mut value = 0u64;
    let mut shift = 0;
    loop {
        let digit = s
            .get(*pos)
            .and_then(|c| BASE64.iter().position(|b| b == c))
            .ok_or_else(|| anyhow!("invalid VLQ in source map"))? as u64;
        *pos += 1;
        if shift > 58 {
            bail!("VLQ overflow in source map");
        }
        value |= (digit & 31) << shift;
        if digit & 32 == 0 {
            return Ok(value);
        }
        shift += 5;
    }
}

fn append_vlq(out: &mut String, mut rest: u64) {
    loop {
        let digit = (rest & 31) as usize;
        rest >>= 5;
        out.push(BASE64[digit | if rest > 0 { 32 } else { 0 }] as char);
        if rest == 0 {
            return;
        }
    }
}

/// `field` with its first value, an absolute offset, moved by `shift`.
/// `signed` VLQs carry a sign bit, as `mappings`' do. Columns after it are
/// relative and stay.
fn shift_first(field: &str, skip: usize, signed: bool, shift: i64) -> Result<String, Error> {
    let mut pos = skip;
    let raw = read_vlq(field.as_bytes(), &mut pos)?;
    let value = if signed {
        let magnitude = (raw >> 1) as i64;
        if raw & 1 == 1 {
            -magnitude
        } else {
            magnitude
        }
    } else {
        raw as i64
    };
    let moved = value
        .checked_add(shift)
        .filter(|v| *v >= 0)
        .ok_or_else(|| anyhow!("source map offset out of range"))?;
    let mut out = field[..skip].to_string();
    append_vlq(
        &mut out,
        if signed {
            (moved as u64) << 1
        } else {
            moved as u64
        },
    );
    out.push_str(&field[pos..]);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A module with a memory of `pages` to 300 pages, the function `run`
    /// (index 1, after an imported one), which has a local and a call, and
    /// "old" at 8 when `data`.
    fn module(pages: u32, data: bool) -> Vec<u8> {
        let data = if data {
            r#"(data (i32.const 8) "old")"#
        } else {
            ""
        };
        wat::parse_str(format!(
            r#"(module
                (import "env" "f" (func $f))
                (memory {pages} 300)
                (func $run (local i32) call $f)
                (func $other (result i32) i32.const 5)
                (export "run" (func $run))
                (export "other" (func $other))
                {data})"#
        ))
        .unwrap()
    }

    fn snapshot(run: u32, memory: &[u8]) -> Vec<u8> {
        let mut snapshot = MAGIC.to_vec();
        snapshot.extend_from_slice(&VERSION.to_le_bytes());
        snapshot.extend_from_slice(&run.to_le_bytes());
        snapshot.extend_from_slice(memory);
        snapshot
    }

    fn memory(pages: usize) -> Vec<u8> {
        let mut memory = vec![0u8; pages * PAGE];
        memory[100..104].copy_from_slice(b"wasm");
        if pages > 1 {
            memory[PAGE + 1] = 9;
        }
        memory
    }

    #[test]
    fn writes_the_memory_and_empties_the_function() {
        for data in [true, false] {
            let wasm = module(1, data);
            let (out, map) = write_snapshot(&wasm, &snapshot(1, &memory(2)), None).unwrap();
            assert!(map.is_none());
            wasmparser::validate(&out).unwrap();
            let text = wasmprinter::print_bytes(&out).unwrap();
            assert!(text.contains("(memory (;0;) 2 300)"), "{text}");
            assert!(text.contains("(i32.const 100) \"wasm\")"), "{text}");
            assert!(text.contains("(i32.const 65537) \"\\09\")"), "{text}");
            assert!(!text.contains("old"), "{text}");
            let run = text.split("(func $run").nth(1).unwrap();
            let run = &run[..run.find("\n  (").unwrap()];
            assert!(!run.contains("call") && !run.contains("local"), "{run}");
            assert!(text.contains("i32.const 5"), "{text}");
        }
    }

    #[test]
    fn keeps_the_code_bytes_and_moves_the_map() {
        // 127 pages take one byte of LEB128 and 128 two, so the code moves
        // by one.
        let wasm = module(127, true);
        let map = r#"{"version":3,"sources":["a.rs"],"names":[],"mappings":"gBAAA,CAAC"}"#;
        let (out, moved) = write_snapshot(&wasm, &snapshot(1, &memory(128)), Some(map)).unwrap();
        let code = |wasm: &[u8]| {
            let (_, _, range) = sections(wasm)
                .unwrap()
                .into_iter()
                .find(|s| s.0 == CODE_SECTION)
                .unwrap();
            wasm[range].to_vec()
        };
        assert_eq!(code(&out).len(), code(&wasm).len());
        assert_eq!(
            section_start(&out, CODE_SECTION).unwrap(),
            section_start(&wasm, CODE_SECTION).unwrap() + 1
        );
        let moved: serde_json::Value = serde_json::from_str(&moved.unwrap()).unwrap();
        // `gB` is 16 and `iB` 17.
        assert_eq!(moved["mappings"], "iBAAA,CAAC");
    }

    #[test]
    fn rejects_another_build_or_version() {
        let wasm = module(1, true);
        // Function 2 returns a value; 0 is imported; 9 doesn't exist.
        for run in [0, 2, 9] {
            let error = write_snapshot(&wasm, &snapshot(run, &memory(1)), None).unwrap_err();
            assert!(
                error.to_string().contains("another build"),
                "{run}: {error}"
            );
        }
        let mut old = snapshot(1, &memory(1));
        old[4] = 0;
        assert!(write_snapshot(&wasm, &old, None)
            .unwrap_err()
            .to_string()
            .contains("version 0"));
        assert!(write_snapshot(&wasm, b"nope", None).is_err());
        let mut ragged = snapshot(1, &memory(1));
        ragged.push(0);
        assert!(write_snapshot(&wasm, &ragged, None).is_err());
        assert!(write_snapshot(&wasm, &snapshot(1, &memory(301)), None).is_err());
    }

    #[test]
    fn shifts_source_maps() {
        // `gB` is 16, `kB` 18: only the first column moves.
        let json = r#"{"version":3,"sources":["a.rs"],"names":[],"mappings":"gBAAA,CAAC","ranges":["EGgBAA,FC","EAkB,FA"]}"#;
        let moved: serde_json::Value =
            serde_json::from_str(&shift_source_map(json, 2).unwrap()).unwrap();
        assert_eq!(moved["mappings"], "kBAAA,CAAC");
        // Unsigned starts, after the flags: `gB` is 32, `kB` 36.
        assert_eq!(moved["ranges"], serde_json::json!(["EGiBAA,FC", "EAmB,FA"]));
        let back = shift_source_map(&shift_source_map(json, 40).unwrap(), -40).unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&back).unwrap(),
            serde_json::from_str::<serde_json::Value>(json).unwrap()
        );
        assert_eq!(shift_source_map(json, 0).unwrap(), json);
        assert!(shift_source_map(json, -100).is_err());
        let empty = r#"{"mappings":"","names":[],"sources":[],"version":3}"#;
        assert_eq!(shift_source_map(empty, 5).unwrap(), empty);
    }

    #[test]
    fn vlq_round_trips() {
        for value in [0u64, 1, 15, 16, 31, 32, 1023, 1 << 20, u32::MAX as u64] {
            let mut s = String::new();
            append_vlq(&mut s, value);
            let mut pos = 0;
            assert_eq!(read_vlq(s.as_bytes(), &mut pos).unwrap(), value);
            assert_eq!(pos, s.len());
        }
    }
}
