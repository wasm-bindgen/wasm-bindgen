use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    pub type Stored;

    // An object type alone: a non-null object that has its properties.
    #[wasm_bindgen(extends = Stored, is_type_of = { body: any, bodyUsed: unknown })]
    pub type StoredBody;

    // A global class, and a property equal to a literal.
    #[wasm_bindgen(is_type_of = DOMException & { name: "AbortError" })]
    pub type AbortError;

    // Alternatives, each tried on its own.
    #[wasm_bindgen(is_type_of = { kind: "fail" } | { kind: "fatal", code: 1 })]
    pub type Failed;

    // Every literal, and names that are no identifier.
    #[wasm_bindgen(
        is_type_of = { ratio: -1.5, ready: true, "last-error": null, "content-type": any }
    )]
    pub type Literals;

    // A union of literals, which the property is read the once for.
    #[wasm_bindgen(is_type_of = { role: "user" | "system" | "developer"; code: 1 | "1" | null; })]
    pub type Role;

    // A class by its path, and a class alone.
    #[wasm_bindgen(is_type_of = Temporal.Duration & { sign: 1 } | Date)]
    pub type Elapsed;

    // The type of value a property holds, among the other properties.
    #[wasm_bindgen(
        is_type_of = { role: "user", content: any[], id: any, "content-type": string }
    )]
    pub type Message;

    // Every type: the words, an array, and any other path as a global class.
    #[wasm_bindgen(
        is_type_of = { a: string, b: number, c: boolean, d: bigint, e: any[], f: unknown[] }
            | { g: Date, h: Temporal.Instant, i: String, j: globalThis.string, k: Array }
    )]
    pub type Kinds;

    // A union of types and of literals, which the property is read the once
    // for.
    #[wasm_bindgen(
        is_type_of = { content: string | any[], at: "now" | number | null | Temporal.Instant }
    )]
    pub type Unions;
}

#[wasm_bindgen(raw_module = "./shapes.js")]
extern "C" {
    // A class of the block's module.
    #[wasm_bindgen(is_type_of = Shape & { sides: 4 })]
    pub type Square;

    // A class alone has an object type with no property: a path alone is a
    // Rust function.
    #[wasm_bindgen(is_type_of = shapes.Polygon & {})]
    pub type Polygon;

    // A property whose type is a class of the block's module.
    #[wasm_bindgen(is_type_of = { outline: Shape, inner: shapes.Polygon | Shape })]
    pub type Outlined;
}

#[wasm_bindgen]
extern "C" {
    // No property: any non-null object.
    #[wasm_bindgen(is_type_of = {})]
    pub type Object;

    // A Rust function has no test in JS, and neither has a block of Rust.
    #[wasm_bindgen(is_type_of = JsValue::is_object)]
    pub type AnyObject;

    #[wasm_bindgen(is_type_of = { JsValue::is_function })]
    pub type AnyFunction;

    #[wasm_bindgen(is_type_of = |value| value.is_string() | value.is_symbol())]
    pub type Key;
}

// A dynamic union reads its variants by their tests.
#[wasm_bindgen(fallback)]
pub enum StoredUnion {
    StoredBody(StoredBody),
    Stored(Stored),
}

#[wasm_bindgen]
pub fn read(value: StoredUnion) -> bool {
    matches!(value, StoredUnion::StoredBody(_))
}

// A variant with a test of its own is read by it, in place of the test of
// its type: one call into JS for each. A class it names is a global.
#[wasm_bindgen]
pub enum Sent {
    #[wasm_bindgen(is_type_of = { role: "user" | "system", content: any[] })]
    Message(Message),
    #[wasm_bindgen(is_type_of = Date & {} | { at: Date })]
    Date(JsValue),
    // A Rust function has no test in JS.
    #[wasm_bindgen(is_type_of = JsValue::is_string)]
    Text(JsValue),
    Stored(StoredBody),
}

#[wasm_bindgen]
pub fn read_sent(value: Sent) -> bool {
    matches!(value, Sent::Message(_))
}

#[wasm_bindgen]
pub fn test(value: &JsValue) -> u32 {
    value.has_type::<AbortError>() as u32
        + value.has_type::<Failed>() as u32
        + value.has_type::<Literals>() as u32
        + value.has_type::<Role>() as u32
        + value.has_type::<Elapsed>() as u32
        + value.has_type::<Square>() as u32
        + value.has_type::<Polygon>() as u32
        + value.has_type::<Message>() as u32
        + value.has_type::<Kinds>() as u32
        + value.has_type::<Unions>() as u32
        + value.has_type::<Outlined>() as u32
        + value.has_type::<Object>() as u32
        + value.has_type::<AnyObject>() as u32
        + value.has_type::<AnyFunction>() as u32
        + value.has_type::<Key>() as u32
}
