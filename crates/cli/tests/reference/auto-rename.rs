use wasm_bindgen::prelude::*;

#[wasm_bindgen(auto_rename)]
extern "C" {
    fn imported_function(some_arg: u32);
    fn to_2d_array();
    #[allow(non_snake_case)]
    fn not__snake_case();

    type ImportedClass;
    #[wasm_bindgen(method)]
    fn some_method(this: &ImportedClass);
    #[wasm_bindgen(method, getter)]
    fn some_prop(this: &ImportedClass) -> u32;
    #[wasm_bindgen(method, setter)]
    fn set_some_prop(this: &ImportedClass, value: u32);
}

#[wasm_bindgen(auto_rename)]
pub fn exported_function(some_arg: u32, _unused_arg: u32, arg_2d: u32) {
    imported_function(some_arg + arg_2d);
    to_2d_array();
    not__snake_case();
}

/// The name is explicit, the parameters are converted.
#[wasm_bindgen(auto_rename, js_name = explicit_name)]
pub fn renamed_by_hand(some_arg: u32, #[wasm_bindgen(js_name = explicit_arg)] other_arg: u32) {
    imported_function(some_arg + other_arg);
}

#[wasm_bindgen(auto_rename)]
pub struct SomeStruct {
    pub some_field: u32,
}

#[wasm_bindgen(auto_rename)]
impl SomeStruct {
    #[wasm_bindgen(constructor)]
    pub fn new(initial_value: u32) -> SomeStruct {
        SomeStruct {
            some_field: initial_value,
        }
    }

    pub fn some_method(
        &self,
        imported_class: &ImportedClass,
        #[wasm_bindgen(param_description = "a converted name")] optional_arg: Option<u32>,
    ) {
        imported_class.some_method();
        imported_class.set_some_prop(imported_class.some_prop() + optional_arg.unwrap_or(0));
    }

    #[wasm_bindgen(getter)]
    pub fn computed_value(&self) -> u32 {
        self.some_field + 1
    }

    #[wasm_bindgen(setter)]
    pub fn set_computed_value(&mut self, new_value: u32) {
        self.some_field = new_value - 1;
    }
}
