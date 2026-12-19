#![doc(html_root_url = "https://docs.rs/wasm-bindgen-shared/0.2")]
#![no_std]

extern crate alloc;

use alloc::string::{String, ToString};

pub mod identifier;
#[cfg(test)]
mod schema_hash_approval;
pub mod tys;

// This gets changed whenever our schema changes.
// At this time versions of wasm-bindgen and wasm-bindgen-cli are required to have the exact same
// SCHEMA_VERSION in order to work together.
pub const SCHEMA_VERSION: &str = "0.2.131";

#[macro_export]
macro_rules! shared_api {
    ($mac:ident) => {
        $mac! {
        struct Program<'a> {
            exports: Vec<Export<'a>>,
            enums: Vec<Enum<'a>>,
            imports: Vec<Import<'a>>,
            structs: Vec<Struct<'a>>,
            // NOTE: Originally typescript_custom_sections are just some strings
            // But the expression type can only be parsed into a string during compilation
            // So when encoding, LitOrExpr contains two types, one is that expressions are parsed into strings during compilation, and the other is can be parsed directly.
            // When decoding, LitOrExpr can be decoded as a string.
            typescript_custom_sections: Vec<LitOrExpr<'a>>,
            local_modules: Vec<LocalModule<'a>>,
            inline_js: Vec<&'a str>,
            unique_crate_identifier: &'a str,
            // `module_path!()` of the macro invocation, so same-named items
            // in different modules of one crate stay distinct.
            module_path: LitOrExpr<'a>,
            package_json: Option<&'a str>,
            linked_modules: Vec<LinkedModule<'a>>,
        }

        struct Import<'a> {
            module: Option<ImportModule<'a>>,
            js_namespace: Option<Vec<String>>,
            reexport: Option<String>,
            generate_typescript: bool,
            kind: ImportKind<'a>,
        }

        struct LinkedModule<'a> {
            module: ImportModule<'a>,
            link_function_name: &'a str,
        }

        enum ImportModule<'a> {
            Named(&'a str),
            RawNamed(&'a str),
            Inline(u32),
        }

        enum ImportKind<'a> {
            Function(ImportFunction<'a>),
            Static(ImportStatic<'a>),
            String(ImportString<'a>),
            Type(ImportType<'a>),
            Enum(StringEnum<'a>),
            DynamicUnion(DynamicUnion<'a>),
        }

        struct ImportFunction<'a> {
            shim: &'a str,
            catch: bool,
            variadic: bool,
            assert_no_shim: bool,
            suspending: bool,
            method: Option<MethodData<'a>>,
            // On a function that is no method: the variable it reads or
            // assigns in place of a call.
            accessor: Option<Accessor<'a>>,
            structural: bool,
            function: Function<'a>,
            // Whether this import uses the per-monomorphisation generic path
            // (`#[wasm_bindgen(experimental_generic_mono)]`) and is therefore bound per
            // concrete instantiation via the `__wbindgen_describe_generic_import`
            // marker rather than a single named descriptor shim. (Type-erasure
            // generic imports do not set this; they bind like normal imports.)
            generic_per_mono: bool,
        }

        // The name is resolved as that of a function is: a global, a member
        // of the `js_namespace` or an export of the module.
        enum Accessor<'a> {
            Getter(&'a str),
            Setter(&'a str),
        }

        struct MethodData<'a> {
            class: &'a str,
            kind: MethodKind<'a>,
        }

        enum MethodKind<'a> {
            Constructor,
            Operation(Operation<'a>),
        }

        struct Operation<'a> {
            is_static: bool,
            kind: OperationKind<'a>,
        }

        enum OperationKind<'a> {
            Regular,
            RegularThis,
            Getter(&'a str),
            Setter(&'a str),
            IndexingGetter,
            IndexingSetter,
            IndexingDeleter,
        }

        struct ImportStatic<'a> {
            name: &'a str,
            shim: &'a str,
        }

        struct ImportString<'a> {
            shim: &'a str,
            string: &'a str,
        }

        struct ImportType<'a> {
            name: &'a str,
            instanceof_shim: &'a str,
            vendor_prefixes: Vec<&'a str>,
            is_type_of: Option<TypeTest<'a>>,
        }

        // An `is_type_of` that is a test in JS, of an imported type or of a
        // variant of a dynamic union, which passes when any alternative does.
        struct TypeTest<'a> {
            shim: &'a str,
            // What follows a `_` after `shim` in the name of the shim of a
            // test that names a class: where the test is written, which a
            // path is read from and only rustc knows. Empty for a test that
            // names none.
            site: LitOrExpr<'a>,
            alternatives: Vec<TypeTestAlternative<'a>>,
        }

        // `value instanceof <class>` where a class is given and "a non-null
        // object" otherwise, then every property in order.
        struct TypeTestAlternative<'a> {
            // The class of the imported type that the test names by its Rust
            // path: the `ImportedClass` that the declaration of the type
            // encoded, which rustc puts here in place of the path.
            class: Option<ImportedClassExpr<'a>>,
            properties: Vec<TypeTestProperty<'a>>,
        }

        // The JS class of an imported type, as the declaration of the type
        // imports it.
        struct ImportedClass<'a> {
            module: Option<ImportedClassModule<'a>>,
            js_namespace: Option<Vec<&'a str>>,
            name: &'a str,
            vendor_prefixes: Vec<&'a str>,
        }

        // An `ImportModule` that is the same in every program: an `inline_js`
        // is not its index in its own program but its `inline_js_identifier`.
        enum ImportedClassModule<'a> {
            Named(&'a str),
            RawNamed(&'a str),
            Inline(&'a str),
        }

        // What an alternative tests of one property of a value: that it is
        // any member of the union that is its type.
        struct TypeTestProperty<'a> {
            name: &'a str,
            members: Vec<TypeTestMember<'a>>,
        }

        enum TypeTestMember<'a> {
            // `"<name>" in value`, whatever the property holds.
            Any,
            // `value.<name> === <literal>`
            Literal(TypeTestValue<'a>),
            // `typeof value.<name>` is the name of the type.
            String,
            Number,
            Boolean,
            BigInt,
            // `Array.isArray(value.<name>)`
            Array,
            // `value.<name> instanceof <class>`, the class named as that of
            // an alternative is.
            Class(ImportedClassExpr<'a>),
        }

        enum TypeTestValue<'a> {
            String(&'a str),
            // A finite number as Rust formats an `f64`.
            Number(&'a str),
            Bool(bool),
            Null,
        }

        struct StringEnum<'a> {
            name: &'a str,
            variant_values: Vec<EnumLiteral<'a>>,
            comments: Vec<&'a str>,
            generate_typescript: bool,
            private: bool,
            js_namespace: Option<Vec<&'a str>>,
        }

        enum StartKind {
            None,
            Public,
            Private,
        }

        // The JS literal of a unit variant; a number is its JS source text.
        enum EnumLiteral<'a> {
            String(&'a str),
            Boolean(bool),
            Number(&'a str),
        }

        struct DynamicUnion<'a> {
            name: &'a str,
            variant_literals: Vec<EnumLiteral<'a>>,
            variant_type_cnt: u32,
            // The test of each variant that is read by one in JS of its own.
            variant_tests: Vec<TypeTest<'a>>,
            comments: Vec<&'a str>,
            generate_typescript: bool,
            private: bool,
            fallback: bool,
        }


        struct Export<'a> {
            class: Option<&'a str>,
            comments: Vec<&'a str>,
            consumed: bool,
            function: Function<'a>,
            js_namespace: Option<Vec<&'a str>>,
            method_kind: MethodKind<'a>,
            start: StartKind,
        }

        struct Enum<'a> {
            name: &'a str,
            signed: bool,
            variants: Vec<EnumVariant<'a>>,
            comments: Vec<&'a str>,
            generate_typescript: bool,
            js_namespace: Option<Vec<&'a str>>,
            private: bool,
        }

        struct EnumVariant<'a> {
            name: &'a str,
            value: u32,
            comments: Vec<&'a str>,
        }

        struct Function<'a> {
            args: Vec<FunctionArgumentData<'a>>,
            asyncness: bool,
            jspi: bool,
            name: &'a str,
            generate_typescript: bool,
            generate_jsdoc: bool,
            variadic: bool,
            ret_ty_override: Option<&'a str>,
            ret_desc: Option<&'a str>,
        }

        struct FunctionArgumentData<'a> {
            name: String,
            ty_override: Option<&'a str>,
            optional: bool,
            desc: Option<&'a str>,
        }

        struct Struct<'a> {
            name: &'a str,
            fields: Vec<StructField<'a>>,
            comments: Vec<&'a str>,
            is_inspectable: bool,
            generate_typescript: bool,
            js_namespace: Option<Vec<&'a str>>,
            private: bool,
            extends: Option<&'a str>,
            extends_js_class: Option<&'a str>,
            extends_js_namespace: Option<Vec<&'a str>>,
            reinit: Option<&'a str>,
        }

        struct StructField<'a> {
            name: &'a str,
            readonly: bool,
            comments: Vec<&'a str>,
            generate_typescript: bool,
            generate_jsdoc: bool,
        }

        struct LocalModule<'a> {
            identifier: &'a str,
            contents: &'a str,
            linked_module: bool,
        }
        }
    }; // end of mac case
} // end of mac definition

/// Compute a "qualified name" by prepending the namespace (joined with `__`) to the js_name.
/// When there is no namespace, this returns the js_name unchanged.
/// This is used to disambiguate internal wasm symbols when the same js_name
/// appears in different namespaces. `__` is used as the separator because
/// double underscores are unlikely to appear in user-defined names.
pub fn qualified_name(js_namespace: Option<&[impl AsRef<str>]>, js_name: &str) -> String {
    match js_namespace {
        Some(ns) if !ns.is_empty() => {
            let mut name = ns
                .iter()
                .map(|s| s.as_ref())
                .collect::<alloc::vec::Vec<_>>()
                .join("__");
            name.push_str("__");
            name.push_str(js_name);
            name
        }
        _ => js_name.to_string(),
    }
}

/// Append the per-crate hash to a wasm shim symbol so that identically named
/// exports from different crates (or different versions of one crate) cannot
/// collide at link time. The macro emits every export shim under this mangled
/// name; cli-support recomputes it from the hash carried in
/// `Program::unique_crate_identifier` and renames the export back to its
/// canonical name once matched.
pub fn mangled_symbol(base: &str, crate_hash: &str) -> String {
    let mut name = base.to_string();
    name.push('_');
    name.push_str(crate_hash);
    name
}

/// [`mangled_symbol`] further qualified by the defining module, for wasm
/// symbols of items that may share a name across modules of one crate. The
/// macro only learns the module path from rustc, so it emits this as
/// `concat!(module_mangled_symbol(base, hash, ""), module_path!())`.
pub fn module_mangled_symbol(base: &str, crate_hash: &str, module_path: &str) -> String {
    let mut name = mangled_symbol(base, crate_hash);
    name.push('_');
    name.push_str(module_path);
    name
}

/// FNV-1a hash of a `module_path!()`, carried by type descriptors to identify
/// the defining module. A `const fn` so the macro can fold it into a constant:
/// the descriptor interpreter cannot read static data, so the string itself
/// cannot be informed at runtime. The macro (through `wasm_bindgen::__rt`)
/// and the CLI must both use this one function.
pub const fn module_path_hash(module_path: &str) -> u32 {
    let bytes = module_path.as_bytes();
    let mut hash = 0x811c_9dc5u32;
    let mut i = 0;
    while i < bytes.len() {
        hash ^= bytes[i] as u32;
        hash = hash.wrapping_mul(0x0100_0193);
        i += 1;
    }
    hash
}

/// What the name of an export starts with that the macro makes for a test
/// that names a class, and that the CLI removes: it keeps what declares the
/// class linked, where the JS of the class is.
pub const KEEP_EXPORT_PREFIX: &str = "__wbindgen_keep_";

/// What an `inline_js` snippet of a crate is named by where its index in its
/// program is not known: its crate and an FNV-1a hash of its text. The macro
/// and the CLI must both use this one function.
pub fn inline_js_identifier(unique_crate_identifier: &str, snippet: &str) -> String {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in snippet.bytes() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    alloc::format!("{unique_crate_identifier}/{hash:016x}")
}

/// Extract the crate name from a `unique_crate_identifier`, which is encoded
/// as `"{crate_name}-{hash}"` (the hash contains no `-`).
pub fn crate_name(unique_crate_identifier: &str) -> &str {
    unique_crate_identifier
        .rsplit_once('-')
        .map_or(unique_crate_identifier, |(name, _)| name)
}

/// Extract the crate hash from a `unique_crate_identifier` (see
/// [`crate_name`]).
pub fn crate_hash(unique_crate_identifier: &str) -> &str {
    unique_crate_identifier
        .rsplit_once('-')
        .map(|(_, hash)| hash)
        .unwrap_or(unique_crate_identifier)
}

pub fn new_function(struct_name: &str) -> String {
    let mut name = "__wbg_".to_string();
    name.extend(struct_name.chars().flat_map(|s| s.to_lowercase()));
    name.push_str("_new");
    name
}

pub fn class_function(struct_name: &str) -> String {
    let mut name = "__wbg_".to_string();
    name.extend(struct_name.chars().flat_map(|s| s.to_lowercase()));
    name.push_str("_class");
    name
}

pub fn free_function(struct_name: &str) -> String {
    let mut name = "__wbg_".to_string();
    name.extend(struct_name.chars().flat_map(|s| s.to_lowercase()));
    name.push_str("_free");
    name
}

pub fn unwrap_function(struct_name: &str) -> String {
    let mut name = "__wbg_".to_string();
    name.extend(struct_name.chars().flat_map(|s| s.to_lowercase()));
    name.push_str("_unwrap");
    name
}

/// Convert a JS-side name into a form suitable as a wasm-side export
/// symbol suffix. Plain identifier names pass through unchanged. The
/// bracket form `"[Symbol.<ident>]"` collapses to `Symbol_<ident>`. Any
/// other non-alphanumeric characters are replaced with `_` so that the
/// result is always a valid C identifier suffix.
fn export_name_suffix(name: &str) -> alloc::borrow::Cow<'_, str> {
    if name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return alloc::borrow::Cow::Borrowed(name);
    }
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            out.push(c);
        } else if c == '.' || c == '[' || c == ']' {
            // Bracket / dotted forms collapse cleanly; we represent
            // `[Symbol.iterator]` as `Symbol_iterator` (the `[` and `]`
            // drop, the `.` becomes `_`).
            if c == '.' {
                out.push('_');
            }
        } else {
            out.push('_');
        }
    }
    alloc::borrow::Cow::Owned(out)
}

/// Symbol name of the wasm export that upcasts a `*const WasmRefCell<Child>`
/// pointer to a cloned `Rc<WasmRefCell<Parent>>` raw pointer. Used by the
/// macro codegen and by cli-support's JS emission to call each other.
pub fn upcast_function(child_struct: &str, parent_struct: &str) -> String {
    let mut name = "__wbg_upcast_".to_string();
    name.extend(child_struct.chars().flat_map(|s| s.to_lowercase()));
    name.push_str("_to_");
    name.extend(parent_struct.chars().flat_map(|s| s.to_lowercase()));
    name
}

pub fn free_function_export_name(function_name: &str) -> String {
    export_name_suffix(function_name).into_owned()
}

pub fn struct_function_export_name(struct_: &str, f: &str) -> String {
    let mut name = struct_
        .chars()
        .flat_map(|s| s.to_lowercase())
        .collect::<String>();
    name.push('_');
    name.push_str(&export_name_suffix(f));
    name
}

pub fn struct_field_get(struct_: &str, f: &str) -> String {
    let mut name = String::from("__wbg_get_");
    name.extend(struct_.chars().flat_map(|s| s.to_lowercase()));
    name.push('_');
    name.push_str(&export_name_suffix(f));
    name
}

pub fn struct_field_set(struct_: &str, f: &str) -> String {
    let mut name = String::from("__wbg_set_");
    name.extend(struct_.chars().flat_map(|s| s.to_lowercase()));
    name.push('_');
    name.push_str(&export_name_suffix(f));
    name
}

pub fn dynamic_union_variant(union_name: &str, variant_idx: u32) -> String {
    let mut name = String::from("__wbg_dynamic_union_");
    name.extend(union_name.chars().flat_map(|s| s.to_lowercase()));
    name.push('_');
    name.push_str(&variant_idx.to_string());
    name
}

pub fn version() -> String {
    let mut v = env!("CARGO_PKG_VERSION").to_string();
    if let Some(s) = option_env!("WBG_VERSION") {
        v.push_str(" (");
        v.push_str(s);
        v.push(')');
    }
    v
}

pub fn escape_string(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\'' => result.push_str("\\'"),
            '"' => result.push_str("\\\""),
            _ => result.push(c),
        }
    }
    result
}
