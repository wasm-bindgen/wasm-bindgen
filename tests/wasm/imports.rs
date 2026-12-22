use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;

#[wasm_bindgen(module = "tests/wasm/imports.js")]
extern "C" {
    fn test_simple();

    fn simple_foo(s: &str);
    fn simple_another(a: u32) -> i32;
    fn simple_take_and_return_bool(a: bool) -> bool;
    fn simple_return_object() -> JsValue;
    #[allow(dead_code)]
    fn missing_symbol(s: &str);
    fn return_string() -> String;
    fn take_and_ret_string(s: String) -> String;
    #[wasm_bindgen(js_name = take_and_ret_string)]
    fn take_and_ret_string2(s: &str) -> String;

    fn exceptions_throw();
    #[wasm_bindgen(catch)]
    fn exceptions_throw2() -> Result<(), JsValue>;
    #[wasm_bindgen(catch, js_name = exceptions_throw2)]
    fn exceptions_throw_i64() -> Result<i64, JsValue>;
    #[wasm_bindgen(catch, js_name = exceptions_throw2)]
    fn exceptions_throw_u64() -> Result<u64, JsValue>;
    #[wasm_bindgen(catch, js_name = exceptions_throw2)]
    fn exceptions_throw_jsvalue() -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = exceptions_throw2)]
    fn exceptions_throw_imported_type() -> Result<StaticMethodCheck, JsValue>;
    #[wasm_bindgen(catch, js_name = exceptions_throw2)]
    fn exceptions_throw_promise() -> js_sys::Promise;
    #[wasm_bindgen(catch, js_name = exceptions_throw2)]
    async fn exceptions_throw_async() -> Result<(), JsValue>;
    #[wasm_bindgen(catch, js_name = exceptions_throw2)]
    fn exceptions_throw_delegating_abi() -> Result<DelegatingAbi, JsValue>;
    fn ignore_rejection(promise: &js_sys::Promise);
    fn return_null() -> JsValue;
    #[wasm_bindgen(catch, js_name = return_null)]
    fn return_null_catch() -> Result<JsValue, JsValue>;
    fn test_exception_propagates();

    fn assert_valid_error(val: JsValue);

    #[wasm_bindgen(thread_local_v2)]
    static IMPORT: JsValue;

    #[wasm_bindgen(js_name = return_three)]
    fn rust_name_for_return_three() -> u32;

    fn underscore(_: u8);

    #[wasm_bindgen(js_name = pub)]
    fn js_function_named_rust_keyword() -> u32;

    #[allow(non_camel_case_types)]
    type bar;
    #[wasm_bindgen(thread_local_v2, js_namespace = bar, js_name = foo)]
    static FOO: JsValue;

    #[cfg(any())]
    #[wasm_bindgen(thread_local_v2, js_name = missing)]
    static GATED: JsValue;
    #[cfg(not(any()))]
    #[wasm_bindgen(thread_local_v2, js_namespace = bar, js_name = foo)]
    static GATED: JsValue;

    fn take_custom_type(f: CustomType) -> CustomType;
    fn touch_custom_type();
    fn custom_type_return_2() -> CustomType;
    #[wasm_bindgen(js_name = interpret_2_as_custom_type)]
    fn js_interpret_2_as_custom_type();

    #[wasm_bindgen(js_name = "baz$")]
    fn renamed_with_dollar_sign();
    #[wasm_bindgen(thread_local_v2, js_name = "$foo")]
    static RENAMED: JsValue;

    fn unused_import();
    fn assert_dead_import_not_generated();
    fn should_call_undefined_functions() -> bool;

    type StaticMethodCheck;
    #[wasm_bindgen(static_method_of = StaticMethodCheck)]
    fn static_method_of_right_this();

    #[wasm_bindgen(thread_local_v2)]
    static STATIC_STRING: String;

    #[derive(Clone)]
    type PassOutOptionUndefined;
    fn get_some_val() -> PassOutOptionUndefined;
    #[wasm_bindgen(js_name = "receive_undefined")]
    fn receive_undefined_ref(arg: Option<&PassOutOptionUndefined>);
    #[wasm_bindgen(js_name = "receive_undefined")]
    fn receive_undefined_owned(arg: Option<PassOutOptionUndefined>);
    #[wasm_bindgen(js_name = "receive_some")]
    fn receive_some_ref(arg: Option<&PassOutOptionUndefined>);
    #[wasm_bindgen(js_name = "receive_some")]
    fn receive_some_owned(arg: Option<PassOutOptionUndefined>);

    #[wasm_bindgen(js_namespace = Math)]
    fn func_from_module_math(a: i32) -> i32;

    #[wasm_bindgen(js_namespace = Number)]
    fn func_from_module_number() -> f64;

    #[wasm_bindgen(js_name = "same_name_from_import")]
    fn same_name_from_import_1(s: i32) -> i32;

    #[wasm_bindgen(js_namespace = same_js_namespace_from_module)]
    fn func_from_module_1_same_js_namespace(s: i32) -> i32;

    #[wasm_bindgen(js_name = "kebab-case")]
    fn kebab_case() -> u32;

    #[wasm_bindgen(js_name = "\"string'literal\nbreakers\r")]
    fn string_literal_breakers() -> u32;

    #[wasm_bindgen(thread_local_v2)]
    static UNDECLARED: Option<u32>;

    #[wasm_bindgen(thread_local_v2, js_namespace = test)]
    static UNDECLARED_NAMESPACE: Option<u32>;

    #[wasm_bindgen(thread_local_v2, js_namespace = ["test1", "test2"])]
    static UNDECLARED_NESTED_NAMESPACE: Option<u32>;

    #[wasm_bindgen(thread_local_v2, js_name = NULLABLE_NULL)]
    static NULLABLE_NULL: Nullable<JsValue>;
    #[wasm_bindgen(thread_local_v2, js_name = NULLABLE_VALUE)]
    static NULLABLE_VALUE: Nullable<JsValue>;
    #[wasm_bindgen(thread_local_v2, js_name = NULLABLE_NULL)]
    static OPTION_NULLABLE_NULL: Nullable<Option<JsValue>>;
    #[wasm_bindgen(thread_local_v2)]
    static UNDECLARED_NULLABLE: Nullable<Option<u32>>;
}

#[wasm_bindgen(module = "tests/wasm/imports_2.js")]
extern "C" {
    #[wasm_bindgen(js_name = "same_name_from_import")]
    fn same_name_from_import_2(s: i32) -> i32;

    #[wasm_bindgen(js_namespace = same_js_namespace_from_module)]
    fn func_from_module_2_same_js_namespace(s: i32) -> i32;
}

#[wasm_bindgen]
extern "C" {
    fn parseInt(a: &str) -> u32;

    #[wasm_bindgen(js_namespace = Math, js_name = "sqrt")]
    fn func_from_global_math(s: f64) -> f64;

    type Number;
    #[wasm_bindgen(getter, static_method_of = Number, js_name = "NAN")]
    fn static_getter_from_global_number() -> f64;
}

#[wasm_bindgen_test]
fn simple() {
    test_simple();
}

#[wasm_bindgen]
pub fn simple_take_str(s: &str) {
    simple_foo(s);
}

#[wasm_bindgen]
pub fn simple_another_thunk(a: u32) -> i32 {
    simple_another(a)
}

#[wasm_bindgen]
pub fn simple_bool_thunk(a: bool) -> bool {
    simple_take_and_return_bool(a)
}

#[wasm_bindgen]
pub fn simple_get_the_object() -> JsValue {
    simple_return_object()
}

#[wasm_bindgen_test]
fn string_ret() {
    assert_eq!(return_string(), "bar");
}

#[wasm_bindgen_test]
fn strings() {
    assert_eq!(take_and_ret_string(String::from("a")), "ab");
    assert_eq!(take_and_ret_string2("b"), "bb");
}

#[wasm_bindgen_test]
fn exceptions() {
    test_exception_propagates();
    assert!(exceptions_throw2().is_err());
}

#[wasm_bindgen]
pub fn exceptions_propagate() {
    exceptions_throw();
}

#[wasm_bindgen_test]
fn exn_caught() {
    assert_valid_error(exceptions_throw2().unwrap_err());
}

#[wasm_bindgen_test]
fn exn_caught_i64() {
    assert_valid_error(exceptions_throw_i64().unwrap_err());
    assert_valid_error(exceptions_throw_u64().unwrap_err());
}

/// A type whose ABI is a `JsValue` handle without being an imported type.
struct DelegatingAbi(#[allow(dead_code)] JsValue);

impl wasm_bindgen::describe::WasmDescribe for DelegatingAbi {
    fn describe() {
        JsValue::describe()
    }
}

impl wasm_bindgen::convert::FromWasmAbi for DelegatingAbi {
    type Abi = <JsValue as wasm_bindgen::convert::FromWasmAbi>::Abi;

    unsafe fn from_abi(js: Self::Abi) -> Self {
        DelegatingAbi(JsValue::from_abi(js))
    }
}

#[wasm_bindgen_test]
async fn exn_caught_jsvalue_does_not_leak_externref() {
    let initial = wasm_bindgen::externref_heap_live_count();
    // Drop each result explicitly so the final measurement happens after all
    // owned error values are released. Nothing up to that measurement yields
    // to the event loop, where work left over from earlier tests releases
    // slots of its own.
    for _ in 0..10 {
        let jsvalue = exceptions_throw_jsvalue();
        assert!(jsvalue.is_err());
        drop(jsvalue);

        let imported_type = exceptions_throw_imported_type();
        assert!(imported_type.is_err());
        drop(imported_type);

        let promise = exceptions_throw_promise();
        ignore_rejection(&promise);
        drop(promise);

        let async_unit = exceptions_throw_async().await;
        assert!(async_unit.is_err());
        drop(async_unit);

        let delegating_abi = exceptions_throw_delegating_abi();
        assert!(delegating_abi.is_err());
        drop(delegating_abi);
    }
    assert_eq!(wasm_bindgen::externref_heap_live_count(), initial);

    assert!(JsFuture::from(exceptions_throw_promise()).await.is_err());
}

#[wasm_bindgen_test]
fn null_return() {
    assert!(return_null().is_null());
    assert!(return_null_catch().unwrap().is_null());
}

#[wasm_bindgen_test]
fn free_imports() {
    assert_eq!(parseInt("3"), 3);
}

#[wasm_bindgen_test]
fn import_a_field() {
    assert_eq!(IMPORT.with(JsValue::as_f64), Some(1.0));
}

#[wasm_bindgen_test]
fn rename() {
    assert_eq!(rust_name_for_return_three(), 3);
}

#[wasm_bindgen_test]
fn underscore_pattern() {
    underscore(2);
}

#[wasm_bindgen_test]
fn rust_keyword() {
    assert_eq!(js_function_named_rust_keyword(), 2);
}

#[wasm_bindgen_test]
fn rust_keyword2() {
    assert_eq!(FOO.with(JsValue::as_f64), Some(3.0));
}

#[wasm_bindgen_test]
fn cfg_static() {
    assert_eq!(GATED.with(JsValue::as_f64), Some(3.0));
}

#[cfg(not(panic = "unwind"))]
#[wasm_bindgen_test]
fn custom_type() {
    take_custom_type(CustomType(()));
    touch_custom_type();
    js_interpret_2_as_custom_type();
}

#[wasm_bindgen]
pub fn interpret_2_as_custom_type() {
    custom_type_return_2();
}

#[wasm_bindgen]
pub struct CustomType(());

#[wasm_bindgen]
impl CustomType {
    pub fn touch(&self) {
        panic!()
    }
}

#[wasm_bindgen_test]
fn rename_with_string() {
    renamed_with_dollar_sign();
}

#[wasm_bindgen_test]
fn rename_static_with_string() {
    assert_eq!(RENAMED.with(JsValue::as_f64), Some(1.0));
}

#[wasm_bindgen_test]
fn dead_imports_not_generated() {
    assert_dead_import_not_generated();
}

#[wasm_bindgen_test]
fn import_inside_function_works() {
    #[wasm_bindgen(module = "tests/wasm/imports.js")]
    extern "C" {
        fn import_inside_function_works();
    }
    import_inside_function_works();
}

#[wasm_bindgen_test]
fn private_module_imports_work() {
    private::foo();
}

mod private {
    use wasm_bindgen::prelude::*;

    pub fn foo() {
        #[wasm_bindgen(module = "tests/wasm/imports.js")]
        extern "C" {
            fn import_inside_private_module();
        }
        import_inside_private_module();
    }
}

#[wasm_bindgen]
extern "C" {
    fn something_not_defined_in_the_environment();

    type TypeThatIsNotDefined;
    #[wasm_bindgen(constructor)]
    fn new() -> TypeThatIsNotDefined;
    #[wasm_bindgen(method)]
    fn method(this: &TypeThatIsNotDefined);
    #[wasm_bindgen(method, getter)]
    fn property(this: &TypeThatIsNotDefined) -> u32;
    #[wasm_bindgen(method, setter)]
    fn set_property(this: &TypeThatIsNotDefined, val: u32);
}

#[wasm_bindgen_test]
fn undefined_function_is_ok() {
    if !should_call_undefined_functions() {
        return;
    }
    something_not_defined_in_the_environment();

    let x = TypeThatIsNotDefined::new();
    x.method();
    x.set_property(x.property());
}

#[wasm_bindgen_test]
fn static_string_ok() {
    STATIC_STRING.with(|s| assert_eq!(*s, "x"));
}

#[wasm_bindgen_test]
fn static_method_of_has_right_this() {
    StaticMethodCheck::static_method_of_right_this();
}

#[wasm_bindgen_test]
fn pass_out_options_as_undefined() {
    receive_undefined_ref(None);
    receive_undefined_ref(None);
    receive_undefined_owned(None);
    receive_undefined_owned(None);

    let v = get_some_val();
    receive_some_ref(Some(&v));
    receive_some_ref(Some(&v));
    receive_some_owned(Some(v.clone()));
    receive_some_owned(Some(v));
}

#[wasm_bindgen_test]
fn func_from_global_and_module_same_js_namespace() {
    assert_eq!(func_from_global_math(4.0), 2.0);
    assert_eq!(func_from_module_math(2), 4);
}
#[wasm_bindgen_test]
fn getter_from_global_and_module_same_name() {
    assert!(Number::static_getter_from_global_number().is_nan());
    assert_eq!(func_from_module_number(), 3.0);
}
#[wasm_bindgen_test]
fn func_from_two_modules_same_js_name() {
    assert_eq!(same_name_from_import_1(1), 3);
    assert_eq!(same_name_from_import_2(1), 4);
}

#[wasm_bindgen_test]
fn func_from_two_modules_same_js_namespace() {
    assert_eq!(func_from_module_1_same_js_namespace(2), 10);
    assert_eq!(func_from_module_2_same_js_namespace(2), 12);
}

#[wasm_bindgen_test]
fn invalid_idents() {
    assert_eq!(kebab_case(), 42);
    assert_eq!(string_literal_breakers(), 42);
}

#[wasm_bindgen_test]
fn undeclared() {
    assert_eq!(UNDECLARED.with(Option::clone), None);
    assert_eq!(UNDECLARED_NAMESPACE.with(Option::clone), None);
    assert_eq!(UNDECLARED_NESTED_NAMESPACE.with(Option::clone), None);
    assert_eq!(
        UNDECLARED_NULLABLE.with(Nullable::clone),
        Nullable::Value(None)
    );
}

#[wasm_bindgen_test]
fn nullable_statics() {
    assert!(NULLABLE_NULL.with(Nullable::is_null));
    assert_eq!(
        NULLABLE_VALUE.with(|v| v.as_ref().unwrap().as_f64()),
        Some(7.0)
    );
    assert!(OPTION_NULLABLE_NULL.with(Nullable::is_null));
}
