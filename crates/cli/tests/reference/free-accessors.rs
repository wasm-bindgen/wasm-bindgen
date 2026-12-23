// FLAGS: --target=bundler
// FLAGS: --target=web
// FLAGS: --target=nodejs
// FLAGS: --target=experimental-nodejs-module
// FLAGS: --target=deno
// FLAGS: --target=module

use wasm_bindgen::prelude::*;

// The export of a module is read as it is on every call: by an ES import,
// which is live, and in CommonJS off the module, where a destructured
// `require` is a copy.
#[wasm_bindgen(module = "counter")]
extern "C" {
    #[wasm_bindgen(getter)]
    fn count() -> u32;
    #[wasm_bindgen(getter, catch)]
    fn fallible() -> Result<u32, JsValue>;
    #[wasm_bindgen(getter)]
    fn label() -> Option<String>;
    #[wasm_bindgen(getter, js_name = "default")]
    fn version() -> String;

    #[wasm_bindgen(getter, js_namespace = config)]
    fn level() -> u32;
    #[wasm_bindgen(setter, js_namespace = config)]
    fn set_level(value: u32);

    // A call of the same module, which is bound as it was.
    fn bump();
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(getter)]
    fn total() -> u32;
    #[wasm_bindgen(setter)]
    fn set_total(value: u32);
    #[wasm_bindgen(getter = total)]
    fn optional_total() -> Option<u32>;

    #[wasm_bindgen(getter, js_namespace = ["app", "state"])]
    fn step() -> u32;
    #[wasm_bindgen(setter, js_namespace = ["app", "state"])]
    fn set_step(value: u32);
    #[wasm_bindgen(getter = step, js_namespace = ["app", "state"])]
    fn optional_step() -> Option<u32>;

    // An assignment is strict mode code where the output is not a module,
    // in the function that makes it.
    #[wasm_bindgen(setter = total, catch)]
    fn try_set_total(value: u32) -> Result<(), JsValue>;

    // The name of a member is a property: a keyword, or no identifier.
    #[wasm_bindgen(getter, js_name = "new", js_namespace = app)]
    fn app_new() -> u32;
    #[wasm_bindgen(setter, js_name = "new", js_namespace = app)]
    fn set_app_new(value: u32);
    #[wasm_bindgen(getter, js_name = "a-b", js_namespace = app)]
    fn app_dashed() -> Option<u32>;
    #[wasm_bindgen(setter, js_name = "a-b", js_namespace = app)]
    fn set_app_dashed(value: u32);
}

#[wasm_bindgen]
pub fn exported() -> Result<(), JsValue> {
    bump();
    set_level(count() + fallible()? + level());
    let _ = label();
    let _ = version();

    set_total(total() + optional_total().unwrap_or(0));
    set_step(step() + optional_step().unwrap_or(0));
    try_set_total(0)?;
    set_app_new(app_new());
    set_app_dashed(app_dashed().unwrap_or(0));
    Ok(())
}
