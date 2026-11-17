pub mod catch_handler;
pub mod export_sp_restore;
pub mod externref;
pub mod jspi;
pub mod jspi_hooks;
pub mod multi_value;
pub mod threads;

use rayon::iter::ParallelIterator;
use walrus::ir::{Try, TryTable, Visitor};

/// Returns true if the module has local exception tags (indicating exception handling support).
pub fn has_local_exception_tags(module: &walrus::Module) -> bool {
    module
        .tags
        .iter()
        .any(|t| matches!(t.kind, walrus::TagKind::Local))
}

/// The version of exception handling used in the module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExceptionHandlingVersion {
    /// No exception handling instructions found
    None,
    /// Legacy EH (phase 1): try/catch/catch_all instructions
    Legacy,
    /// Modern EH (phase 4): try_table instruction
    Modern,
    ModernButWithPanicAbort,
}

impl ExceptionHandlingVersion {
    /// Whether a Rust panic can unwind out of an export. `Modern` and
    /// `ModernButWithPanicAbort` share a dialect but not this answer, so ask
    /// here rather than matching on the dialect at the call site.
    pub fn unwinds(self) -> bool {
        matches!(self, Self::Legacy | Self::Modern)
    }
}

/// Detect which exception handling version is used in the module.
///
/// Scans all functions for `Try` (legacy) vs `TryTable` (modern) instructions.
/// If both are present, returns `Modern` as the module likely supports both.
pub fn detect_exception_handling_version(
    module: &walrus::Module,
    enable_abort_handler: bool,
) -> ExceptionHandlingVersion {
    struct EhDetector {
        has_try: bool,
        has_try_table: bool,
    }

    impl<'instr> Visitor<'instr> for EhDetector {
        fn visit_try(&mut self, _: &Try) {
            self.has_try = true;
        }

        fn visit_try_table(&mut self, _: &TryTable) {
            self.has_try_table = true;
        }
    }

    let (has_try, has_try_table) = module
        .funcs
        .par_iter_local()
        .map(|(_id, local)| {
            let mut detector = EhDetector {
                has_try: false,
                has_try_table: false,
            };
            walrus::ir::dfs_in_order(&mut detector, local, local.entry_block());
            (detector.has_try, detector.has_try_table)
        })
        .reduce(|| (false, false), |a, b| (a.0 || b.0, a.1 || b.1));

    match (has_try_table, has_try, enable_abort_handler) {
        (true, _, _) => ExceptionHandlingVersion::Modern,
        (false, true, _) => ExceptionHandlingVersion::Legacy,
        (false, false, true) => ExceptionHandlingVersion::ModernButWithPanicAbort,
        (false, false, false) => ExceptionHandlingVersion::None,
    }
}

/// If a start function is present, it removes it from the `start` section
/// of the Wasm module and then moves it to an exported function, named
/// `__wbindgen_start`. Returns the new export, or `None` if the module has
/// no start function.
pub(crate) fn unstart_start_function(module: &mut walrus::Module) -> Option<walrus::ExportId> {
    let start = module.start.take()?;
    Some(module.exports.add("__wbindgen_start", start))
}

#[cfg(test)]
pub(crate) fn parse_wat(wat: &str) -> walrus::Module {
    let wasm = wat::parse_str(wat).unwrap();
    walrus::ModuleConfig::new()
        .generate_producers_section(false)
        .parse(&wasm)
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_eh_version_none() {
        let wat = r#"
            (module
                (func $foo
                    i32.const 1
                    drop
                )
                (export "foo" (func $foo))
            )
        "#;
        let module = parse_wat(wat);
        assert_eq!(
            detect_exception_handling_version(&module, false),
            ExceptionHandlingVersion::None
        );
    }

    #[test]
    fn detect_eh_version_legacy() {
        // Legacy EH uses try/catch_all/end syntax
        let wat = r#"
            (module
                (func $foo
                    try
                        i32.const 1
                        drop
                    catch_all
                    end
                )
                (export "foo" (func $foo))
            )
        "#;
        let module = parse_wat(wat);
        assert_eq!(
            detect_exception_handling_version(&module, false),
            ExceptionHandlingVersion::Legacy
        );
    }

    #[test]
    fn detect_eh_version_modern() {
        // Modern EH uses try_table with catch_all targeting a block label
        let wat = r#"
            (module
                (func $foo
                    (block $catch
                        (try_table (catch_all $catch)
                            i32.const 1
                            drop
                        )
                    )
                )
                (export "foo" (func $foo))
            )
        "#;
        let module = parse_wat(wat);
        assert_eq!(
            detect_exception_handling_version(&module, false),
            ExceptionHandlingVersion::Modern
        );
    }

    #[test]
    fn detect_eh_version_both_prefers_modern() {
        // If a module somehow has both, we prefer modern
        let wat = r#"
            (module
                (func $foo
                    try
                        i32.const 1
                        drop
                    catch_all
                    end
                )
                (func $bar
                    (block $catch
                        (try_table (catch_all $catch)
                            i32.const 1
                            drop
                        )
                    )
                )
                (export "foo" (func $foo))
                (export "bar" (func $bar))
            )
        "#;
        let module = parse_wat(wat);
        assert_eq!(
            detect_exception_handling_version(&module, false),
            ExceptionHandlingVersion::Modern
        );
    }
}
