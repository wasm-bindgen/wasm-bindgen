#![allow(unused_imports)]
#![allow(clippy::all)]
use super::*;
use wasm_bindgen::prelude::*;
#[cfg(web_sys_unstable_apis)]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(
        extends = "WritableStreamDefaultWriter",
        extends = "::js_sys::Object",
        js_name = "WebTransportWriter",
        typescript_type = "WebTransportWriter"
    )]
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[doc = "The `WebTransportWriter` class."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/WebTransportWriter)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `WebTransportWriter`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub type WebTransportWriter;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(method, js_class = "WebTransportWriter", js_name = "atomicWrite")]
    #[doc = "The `atomicWrite()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/WebTransportWriter/atomicWrite)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `WebTransportWriter`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn atomic_write(this: &WebTransportWriter) -> ::js_sys::Promise<::js_sys::Undefined>;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(method, js_class = "WebTransportWriter", js_name = "atomicWrite")]
    #[doc = "The `atomicWrite()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/WebTransportWriter/atomicWrite)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `WebTransportWriter`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn atomic_write_with_chunk(
        this: &WebTransportWriter,
        chunk: &::wasm_bindgen::JsValue,
    ) -> ::js_sys::Promise<::js_sys::Undefined>;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(catch, method, js_class = "WebTransportWriter")]
    #[doc = "The `commit()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/WebTransportWriter/commit)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `WebTransportWriter`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn commit(this: &WebTransportWriter) -> Result<(), JsValue>;
}
