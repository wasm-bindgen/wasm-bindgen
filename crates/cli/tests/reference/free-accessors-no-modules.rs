// FLAGS: --target=no-modules

use wasm_bindgen::prelude::*;

// A classic script has no module to import of, and is not strict mode code:
// each function that assigns is.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(getter)]
    fn total() -> u32;
    #[wasm_bindgen(setter)]
    fn set_total(value: u32);
    #[wasm_bindgen(getter = total)]
    fn optional_total() -> Option<u32>;
    #[wasm_bindgen(setter = total, catch)]
    fn try_set_total(value: u32) -> Result<(), JsValue>;

    #[wasm_bindgen(getter, js_namespace = ["app", "state"])]
    fn step() -> u32;
    #[wasm_bindgen(setter, js_namespace = ["app", "state"])]
    fn set_step(value: u32);
    #[wasm_bindgen(setter = label, js_namespace = ["app", "state"])]
    fn set_label(value: String);
}

#[wasm_bindgen]
pub fn exported() -> Result<(), JsValue> {
    set_total(total() + optional_total().unwrap_or(0));
    try_set_total(0)?;
    set_step(step());
    set_label(String::new());
    Ok(())
}
