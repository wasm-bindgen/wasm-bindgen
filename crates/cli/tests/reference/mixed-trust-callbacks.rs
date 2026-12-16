use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    fn call_trusted(f: &dyn Fn(u32));
}

#[wasm_bindgen(module = "untrusted")]
extern "C" {
    fn call_untrusted_a(f: &dyn Fn(u32));
    fn call_untrusted_b(f: &dyn Fn(u32));
}

#[wasm_bindgen]
pub fn mixed_trust() {
    call_trusted(&|x| {
        let _ = x;
    });
    call_untrusted_a(&|x| {
        let _ = x;
    });
    call_untrusted_b(&|x| {
        let _ = x;
    });
}
