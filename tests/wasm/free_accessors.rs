use js_sys::Error;
use wasm_bindgen::prelude::*;
use wasm_bindgen_test::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(getter)]
    fn free_accessors_let() -> u32;
    #[wasm_bindgen(setter)]
    fn set_free_accessors_let(value: u32);
    #[wasm_bindgen(getter = free_accessors_let)]
    fn read_let() -> u32;
    #[wasm_bindgen(setter = free_accessors_let)]
    fn write_let(value: u32);
    #[wasm_bindgen(getter, js_name = "free_accessors_let")]
    fn renamed_let() -> u32;
    #[wasm_bindgen(setter, js_name = "free_accessors_let")]
    fn set_renamed_let(value: u32);

    #[wasm_bindgen(getter)]
    fn free_accessors_var() -> u32;
    #[wasm_bindgen(setter)]
    fn set_free_accessors_var(value: u32);

    #[wasm_bindgen(getter)]
    fn free_accessors_null() -> Option<String>;
    #[wasm_bindgen(getter)]
    fn free_accessors_text() -> Option<String>;
    #[wasm_bindgen(setter)]
    fn set_free_accessors_text(value: Option<&str>);
    #[wasm_bindgen(getter)]
    fn free_accessors_undeclared() -> Option<u32>;

    #[wasm_bindgen(getter, catch)]
    fn free_accessors_throwing() -> Result<JsValue, JsValue>;
    #[wasm_bindgen(setter, catch)]
    fn set_free_accessors_throwing(value: u32) -> Result<(), JsValue>;
    #[wasm_bindgen(getter, catch, js_name = free_accessors_let)]
    fn caught_let() -> Result<u32, JsValue>;
    #[wasm_bindgen(getter, catch)]
    fn free_accessors_missing() -> Result<u32, JsValue>;
    #[wasm_bindgen(getter, catch, js_name = free_accessors_missing)]
    fn caught_missing_option() -> Result<Option<u32>, JsValue>;
    #[wasm_bindgen(setter, catch)]
    fn set_free_accessors_const(value: u32) -> Result<(), JsValue>;
    #[wasm_bindgen(setter, catch)]
    fn set_free_accessors_unassigned(value: u32) -> Result<(), JsValue>;
    #[wasm_bindgen(getter)]
    fn free_accessors_readonly() -> u32;
    #[wasm_bindgen(setter, catch)]
    fn set_free_accessors_readonly(value: u32) -> Result<(), JsValue>;
    #[wasm_bindgen(getter)]
    fn eval() -> JsValue;

    #[wasm_bindgen(getter, js_namespace = free_accessors_ns)]
    fn value() -> u32;
    #[wasm_bindgen(setter, js_namespace = free_accessors_ns)]
    fn set_value(value: u32);
    #[wasm_bindgen(getter = value, js_namespace = ["free_accessors_ns", "inner"])]
    fn inner_value() -> u32;
    #[wasm_bindgen(setter = value, js_namespace = ["free_accessors_ns", "inner"])]
    fn set_inner_value(value: u32);
    #[wasm_bindgen(getter, js_namespace = free_accessors_ns)]
    fn text() -> Option<String>;
    #[wasm_bindgen(getter, js_namespace = ["free_accessors_ns", "absent"])]
    fn nowhere() -> Option<u32>;
    #[wasm_bindgen(getter, catch, js_namespace = free_accessors_ns, js_name = throwing)]
    fn ns_throwing() -> Result<JsValue, JsValue>;
    #[wasm_bindgen(setter, catch, js_namespace = free_accessors_ns, js_name = throwing)]
    fn set_ns_throwing(value: u32) -> Result<(), JsValue>;
    #[wasm_bindgen(getter, js_namespace = free_accessors_ns)]
    fn getter_only() -> u32;
    #[wasm_bindgen(setter, catch, js_namespace = free_accessors_ns)]
    fn set_getter_only(value: u32) -> Result<(), JsValue>;
    #[wasm_bindgen(getter = value, js_namespace = free_accessors_frozen)]
    fn frozen_value() -> u32;
    #[wasm_bindgen(setter = value, catch, js_namespace = free_accessors_frozen)]
    fn set_frozen_value(value: u32) -> Result<(), JsValue>;

    // The name of a member is a property, which a keyword can be, as can
    // what is no identifier.
    #[wasm_bindgen(getter, js_name = "new", js_namespace = free_accessors_ns)]
    fn ns_new() -> u32;
    #[wasm_bindgen(setter, js_name = "new", js_namespace = free_accessors_ns)]
    fn set_ns_new(value: u32);
    #[wasm_bindgen(getter, js_name = "a-b", js_namespace = free_accessors_ns)]
    fn ns_dashed() -> Option<u32>;
    #[wasm_bindgen(setter, js_name = "a-b", js_namespace = free_accessors_ns)]
    fn set_ns_dashed(value: u32);
}

#[wasm_bindgen(js_namespace = ["free_accessors_ns", "inner"])]
extern "C" {
    #[wasm_bindgen(getter = value)]
    fn block_inner_value() -> u32;
    #[wasm_bindgen(setter = value)]
    fn set_block_inner_value(value: u32);
}

#[wasm_bindgen(module = "tests/wasm/free_accessors.js")]
extern "C" {
    fn global_let() -> u32;
    fn global_var() -> u32;
    fn global_ns_value() -> u32;
    fn global_ns_inner_value() -> u32;
    fn bump_globals();
    fn own_global(name: &str) -> bool;

    #[wasm_bindgen(getter)]
    fn count() -> u32;
    #[wasm_bindgen(getter = count)]
    fn read_count() -> u32;
    #[wasm_bindgen(getter, js_name = "count")]
    fn renamed_count() -> u32;
    fn bump_count();

    #[wasm_bindgen(getter)]
    fn nothing() -> Option<String>;
    #[wasm_bindgen(getter, catch)]
    fn throwing() -> Result<JsValue, JsValue>;

    #[wasm_bindgen(getter, js_namespace = config)]
    fn level() -> u32;
    #[wasm_bindgen(setter, js_namespace = config)]
    fn set_level(value: u32);
    #[wasm_bindgen(getter, js_namespace = ["config", "nested"])]
    fn label() -> String;
    #[wasm_bindgen(setter, js_namespace = ["config", "nested"])]
    fn set_label(value: &str);
    fn replace_config();
    fn config_level() -> u32;
    fn config_label() -> String;
    #[wasm_bindgen(getter = level, js_namespace = frozen)]
    fn frozen_level() -> u32;
    #[wasm_bindgen(setter = level, catch, js_namespace = frozen)]
    fn set_frozen_level(value: u32) -> Result<(), JsValue>;

    #[wasm_bindgen(getter, js_name = "default")]
    fn default_export() -> String;
}

fn message(error: JsValue) -> String {
    error.unchecked_into::<Error>().message().into()
}

fn name(error: JsValue) -> String {
    error.unchecked_into::<Error>().name().into()
}

#[wasm_bindgen_test]
fn global_reads_are_fresh() {
    let (before_let, before_var) = (free_accessors_let(), free_accessors_var());
    assert_eq!(before_let, global_let());
    assert_eq!(before_var, global_var());
    bump_globals();
    assert_eq!(free_accessors_let(), before_let + 1);
    assert_eq!(free_accessors_var(), before_var + 1);
    assert_eq!(read_let(), before_let + 1);
    assert_eq!(renamed_let(), before_let + 1);
    assert_eq!(caught_let().unwrap(), before_let + 1);
}

#[wasm_bindgen_test]
fn global_writes() {
    set_free_accessors_let(20);
    assert_eq!(global_let(), 20);
    assert_eq!(free_accessors_let(), 20);
    write_let(21);
    assert_eq!(global_let(), 21);
    assert_eq!(read_let(), 21);
    set_renamed_let(22);
    assert_eq!(global_let(), 22);
    assert_eq!(renamed_let(), 22);
    // A `let` is no property of the global object, and a write of it adds
    // none.
    assert!(!own_global("free_accessors_let"));

    set_free_accessors_var(30);
    assert_eq!(global_var(), 30);
    assert_eq!(free_accessors_var(), 30);
    assert!(own_global("free_accessors_var"));
}

#[wasm_bindgen_test]
fn global_options() {
    assert_eq!(free_accessors_null(), None);
    assert_eq!(free_accessors_undeclared(), None);
    assert_eq!(free_accessors_text().as_deref(), Some("a"));
    set_free_accessors_text(None);
    assert_eq!(free_accessors_text(), None);
    set_free_accessors_text(Some("b"));
    assert_eq!(free_accessors_text().as_deref(), Some("b"));
}

#[wasm_bindgen_test]
fn global_catch() {
    assert_eq!(
        message(free_accessors_throwing().unwrap_err()),
        "global getter"
    );
    assert_eq!(
        message(set_free_accessors_throwing(1).unwrap_err()),
        "global setter"
    );
    assert_eq!(
        name(free_accessors_missing().unwrap_err()),
        "ReferenceError"
    );
    assert_eq!(caught_missing_option().unwrap(), None);
    assert_eq!(name(set_free_accessors_const(1).unwrap_err()), "TypeError");
}

// An assignment is strict whatever the generated JavaScript is: it declares
// no global, and one that has no effect throws.
#[wasm_bindgen_test]
fn global_writes_are_strict() {
    assert_eq!(
        name(set_free_accessors_unassigned(1).unwrap_err()),
        "ReferenceError"
    );
    assert!(!own_global("free_accessors_unassigned"));

    assert_eq!(
        name(set_free_accessors_readonly(2).unwrap_err()),
        "TypeError"
    );
    assert_eq!(free_accessors_readonly(), 1);
}

#[wasm_bindgen_test]
fn global_eval_is_read() {
    assert!(eval().is_function());
}

#[wasm_bindgen_test]
fn namespace_reads_are_fresh() {
    let (before, before_inner) = (value(), inner_value());
    bump_globals();
    assert_eq!(value(), before + 1);
    assert_eq!(inner_value(), before_inner + 1);
    assert_eq!(block_inner_value(), before_inner + 1);
    assert_eq!(text(), None);
    assert_eq!(nowhere(), None);
}

#[wasm_bindgen_test]
fn namespace_writes() {
    set_value(7);
    assert_eq!(global_ns_value(), 7);
    assert_eq!(value(), 7);
    set_inner_value(70);
    assert_eq!(global_ns_inner_value(), 70);
    assert_eq!(inner_value(), 70);
    set_block_inner_value(71);
    assert_eq!(global_ns_inner_value(), 71);
    assert_eq!(block_inner_value(), 71);
}

#[wasm_bindgen_test]
fn namespace_catch() {
    assert_eq!(message(ns_throwing().unwrap_err()), "namespace getter");
    assert_eq!(message(set_ns_throwing(1).unwrap_err()), "namespace setter");
}

#[wasm_bindgen_test]
fn namespace_writes_are_strict() {
    assert_eq!(name(set_getter_only(2).unwrap_err()), "TypeError");
    assert_eq!(getter_only(), 1);
    assert_eq!(name(set_frozen_value(2).unwrap_err()), "TypeError");
    assert_eq!(frozen_value(), 1);
    assert_eq!(name(set_frozen_level(2).unwrap_err()), "TypeError");
    assert_eq!(frozen_level(), 1);
}

#[wasm_bindgen_test]
fn namespace_member_names() {
    assert_eq!(ns_new(), 2);
    set_ns_new(20);
    assert_eq!(ns_new(), 20);
    assert_eq!(ns_dashed(), Some(3));
    set_ns_dashed(30);
    assert_eq!(ns_dashed(), Some(30));
}

#[wasm_bindgen_test]
fn module_reads_are_fresh() {
    let before = count();
    bump_count();
    assert_eq!(count(), before + 1);
    assert_eq!(read_count(), before + 1);
    assert_eq!(renamed_count(), before + 1);
    assert_eq!(nothing(), None);
    assert_eq!(message(throwing().unwrap_err()), "module getter");
    assert_eq!(default_export(), "the default export");
}

#[wasm_bindgen_test]
fn module_namespace() {
    set_level(4);
    assert_eq!(config_level(), 4);
    assert_eq!(level(), 4);
    set_label("c");
    assert_eq!(config_label(), "c");
    assert_eq!(label(), "c");

    // The namespace is the export of the module as it is now.
    replace_config();
    assert_eq!(level(), 30);
    assert_eq!(label(), "b");
    set_level(31);
    assert_eq!(config_level(), 31);
}
