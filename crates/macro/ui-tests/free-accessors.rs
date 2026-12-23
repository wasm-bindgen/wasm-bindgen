use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(getter)]
    fn getter_with_argument(value: u32) -> u32;

    #[wasm_bindgen(setter)]
    fn set_without_argument();

    #[wasm_bindgen(setter)]
    fn set_with_two_arguments(a: u32, b: u32);

    #[wasm_bindgen(setter)]
    fn set_returning(value: u32) -> u32;

    #[wasm_bindgen(setter, catch)]
    fn set_returning_caught(value: u32) -> Result<u32, JsValue>;

    #[wasm_bindgen(setter)]
    fn unprefixed_setter(value: u32);

    #[wasm_bindgen(getter, variadic)]
    fn variadic_getter() -> u32;

    #[wasm_bindgen(setter, variadic)]
    fn set_variadic(values: Box<[u32]>);

    #[wasm_bindgen(getter)]
    async fn async_getter() -> JsValue;

    #[wasm_bindgen(getter = "[Symbol.iterator]")]
    fn symbol_getter() -> JsValue;

    #[wasm_bindgen(setter, js_name = "[Symbol.iterator]")]
    fn set_symbol(value: &JsValue);

    #[wasm_bindgen(getter, js_name = "class")]
    fn keyword_getter() -> JsValue;

    // These are fine.
    #[wasm_bindgen(getter)]
    fn global() -> u32;
    #[wasm_bindgen(setter)]
    fn set_global(value: u32);
    #[wasm_bindgen(setter, catch)]
    fn set_global_caught(value: u32) -> Result<(), JsValue>;
    #[wasm_bindgen(setter = global)]
    fn write_global(value: u32) -> ();
    #[wasm_bindgen(getter = "[Symbol.iterator]", js_namespace = Array)]
    fn namespace_symbol() -> JsValue;
    #[wasm_bindgen(getter, js_name = "class", js_namespace = ns)]
    fn namespace_keyword() -> JsValue;
}

#[wasm_bindgen(module = "m")]
extern "C" {
    #[wasm_bindgen(setter)]
    fn set_module_export(value: u32);

    #[wasm_bindgen(getter = "[Symbol.iterator]")]
    fn module_symbol() -> JsValue;

    // These are fine.
    #[wasm_bindgen(getter)]
    fn module_export() -> u32;
    #[wasm_bindgen(getter, js_namespace = config)]
    fn level() -> u32;
    #[wasm_bindgen(setter, js_namespace = config)]
    fn set_level(value: u32);
}

#[wasm_bindgen(raw_module = "./m.js")]
extern "C" {
    #[wasm_bindgen(setter = count)]
    fn write_raw_module_export(value: u32);
}

#[wasm_bindgen(inline_js = "export let count = 0;")]
extern "C" {
    #[wasm_bindgen(setter, js_name = count)]
    fn set_inline_js_export(value: u32);
}

// The name of a global is a binding that the glue reads and assigns, so it
// is an identifier that can name a variable.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(getter)]
    fn new() -> u32;

    #[wasm_bindgen(setter)]
    fn set_this(value: u32);

    #[wasm_bindgen(setter)]
    fn set_true(value: bool);

    #[wasm_bindgen(getter, js_name = "null")]
    fn null_getter() -> JsValue;

    #[wasm_bindgen(getter = super)]
    fn super_getter() -> JsValue;

    #[wasm_bindgen(getter)]
    fn arguments() -> JsValue;

    #[wasm_bindgen(setter)]
    fn set_arguments(value: &JsValue);

    #[wasm_bindgen(setter)]
    fn set_eval(value: &JsValue);

    #[wasm_bindgen(getter, js_name = "await")]
    fn await_getter() -> JsValue;

    #[wasm_bindgen(getter, js_name = "a-b")]
    fn dashed_getter() -> u32;

    #[wasm_bindgen(setter, js_name = "a-b")]
    fn set_dashed(value: u32);

    #[wasm_bindgen(getter, js_name = "1x")]
    fn digit_getter() -> u32;

    #[wasm_bindgen(getter, js_name = "")]
    fn empty_getter() -> u32;

    #[wasm_bindgen(setter, js_name = "a.b")]
    fn set_dotted(value: u32);

    // These are fine.
    #[wasm_bindgen(getter)]
    fn eval() -> JsValue;
    #[wasm_bindgen(getter, js_name = "new", js_namespace = ns)]
    fn namespace_new() -> u32;
    #[wasm_bindgen(setter, js_name = "this", js_namespace = ns)]
    fn set_namespace_this(value: u32);
    #[wasm_bindgen(getter, js_name = "a-b", js_namespace = ns)]
    fn namespace_dashed() -> u32;
    #[wasm_bindgen(setter, js_name = "a-b", js_namespace = ns)]
    fn set_namespace_dashed(value: u32);
}

#[wasm_bindgen(module = "m")]
extern "C" {
    // These are fine: the export of a module is named as that of a function.
    #[wasm_bindgen(getter, js_name = "default")]
    fn version() -> String;
    #[wasm_bindgen(getter, js_name = "a-b")]
    fn module_dashed() -> u32;
}

fn main() {}
