use crate::JsValue;

/// A Rust struct exported to JS as a class, which every `#[wasm_bindgen]`
/// struct is.
pub trait ExportedClass {
    /// The JS class the struct is exported as, that is its constructor
    /// function: what `new` is called on in JS, and what holds the class's
    /// `prototype` and statics.
    ///
    /// ```ignore
    /// #[wasm_bindgen]
    /// pub struct Counter {
    ///     count: u32,
    /// }
    ///
    /// // `Counter` in JS
    /// let class: JsValue = Counter::js_class();
    /// ```
    fn js_class() -> JsValue;
}
