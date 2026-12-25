use wasm_bindgen::prelude::*;
use wasm_bindgen_test::*;

#[wasm_bindgen(module = "tests/wasm/auto_rename.js", auto_rename)]
extern "C" {
    fn add_one(x: u32) -> u32;
    #[wasm_bindgen(js_name = explicit_name)]
    fn renamed_by_hand() -> u32;
    fn _keeps_underscores_() -> u32;
    fn to_2d_array() -> u32;
    #[allow(non_snake_case)]
    fn alreadyCamel_case() -> u32;
    #[allow(non_snake_case)]
    fn not__snake_case() -> u32;
    #[wasm_bindgen(js_namespace = some_space)]
    fn in_namespace() -> u32;

    #[wasm_bindgen(thread_local_v2)]
    static SOME_CONSTANT: u32;
    #[allow(non_upper_case_globals)]
    #[wasm_bindgen(thread_local_v2)]
    static snake_case_static: u32;

    #[allow(non_camel_case_types)]
    type snake_case_type;
    #[wasm_bindgen(constructor)]
    fn new() -> snake_case_type;

    type ImportedClass;
    #[wasm_bindgen(constructor)]
    fn new() -> ImportedClass;
    #[wasm_bindgen(static_method_of = ImportedClass)]
    fn static_method() -> u32;
    #[wasm_bindgen(method)]
    fn some_method(this: &ImportedClass) -> u32;
    #[wasm_bindgen(method, getter)]
    fn some_prop(this: &ImportedClass) -> u32;
    #[wasm_bindgen(method, setter)]
    fn set_some_prop(this: &ImportedClass, value: u32);
    #[wasm_bindgen(method, getter = other_prop)]
    fn get_other_prop(this: &ImportedClass) -> u32;

    fn test_exports();
}

#[wasm_bindgen(auto_rename)]
pub fn auto_renamed_function(some_arg: u32) -> u32 {
    some_arg + 1
}

#[allow(non_camel_case_types)]
#[wasm_bindgen(auto_rename)]
pub struct snake_case_struct {
    pub some_field: u32,
}

#[wasm_bindgen(auto_rename)]
pub struct TupleStruct(pub u32);

#[wasm_bindgen(auto_rename)]
impl TupleStruct {}

#[wasm_bindgen(auto_rename)]
extern "C" {
    type NoFunctions;
}

#[wasm_bindgen(auto_rename, inspectable)]
#[derive(Default)]
pub struct AutoRenamed {
    pub first_field: u32,
    #[wasm_bindgen(js_name = explicit_field)]
    pub second_field: u32,
    pub r#type: u32,
    hidden: u32,
}

#[wasm_bindgen(auto_rename)]
impl AutoRenamed {
    #[wasm_bindgen(constructor)]
    pub fn new_with_defaults() -> AutoRenamed {
        AutoRenamed::default()
    }

    pub fn static_method() -> u32 {
        1
    }

    pub fn some_method(&self) -> u32 {
        2
    }

    pub fn set_not_a_setter(&self) -> u32 {
        3
    }

    #[wasm_bindgen(js_name = explicit_method)]
    pub fn renamed_by_hand(&self) -> u32 {
        4
    }

    #[wasm_bindgen(getter)]
    pub fn hidden_value(&self) -> u32 {
        self.hidden
    }

    #[wasm_bindgen(setter)]
    pub fn set_hidden_value(&mut self, value: u32) {
        self.hidden = value;
    }

    #[wasm_bindgen(getter = explicit_getter)]
    pub fn renamed_getter(&self) -> u32 {
        5
    }

    pub fn r#move(&self) -> u32 {
        7
    }

    pub fn not_ascii_é(&self) -> u32 {
        8
    }

    #[cfg(any())]
    pub fn some_method(&self) {}
}

#[wasm_bindgen]
impl AutoRenamed {
    pub fn other_block(&self) -> u32 {
        6
    }
}

#[wasm_bindgen_test]
fn imports() {
    assert_eq!(add_one(1), 2);
    assert_eq!(renamed_by_hand(), 3);
    assert_eq!(_keeps_underscores_(), 4);
    assert_eq!(to_2d_array(), 5);
    assert_eq!(alreadyCamel_case(), 6);
    assert_eq!(not__snake_case(), 13);
    assert_eq!(in_namespace(), 7);
    assert_eq!(SOME_CONSTANT.with(|x| *x), 8);
    assert_eq!(snake_case_static.with(|x| *x), 14);
    snake_case_type::new();

    assert_eq!(ImportedClass::static_method(), 9);
    let class = ImportedClass::new();
    assert_eq!(class.some_method(), 10);
    class.set_some_prop(11);
    assert_eq!(class.some_prop(), 12);
    assert_eq!(class.get_other_prop(), 12);
}

#[wasm_bindgen_test]
fn exports() {
    test_exports();
}
