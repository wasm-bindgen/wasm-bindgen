// DEPENDENCY: js-sys = { path = '{root}/crates/js-sys' }

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    pub type Stored;

    // An object type alone: a non-null object that has its properties.
    #[wasm_bindgen(extends = Stored, is_type_of = { body: any, bodyUsed: unknown })]
    pub type StoredBody;

    // A name alone is a property that only has to be there.
    #[wasm_bindgen(is_type_of = { body, "content-type"; kind: "ok" })]
    pub type Shorthand;

    // A class is the path of an imported type, and a property equal to a
    // literal.
    pub type DOMException;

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

    // A class in a namespace, under one of its vendor prefixes and of
    // another crate, the last one alone.
    #[wasm_bindgen(js_namespace = Temporal)]
    pub type Duration;
    #[wasm_bindgen(vendor_prefix = webkit)]
    pub type AudioContext;

    #[wasm_bindgen(is_type_of = Duration & { sign: 1 } | AudioContext & {} | js_sys::Date)]
    pub type Elapsed;

    // A class that the JS of the test would hold a property under.
    #[wasm_bindgen(js_name = property)]
    pub type Property;

    #[wasm_bindgen(is_type_of = Property & { kind: "a" | "b" })]
    pub type PropertyKind;

    // The type of value a property holds, among the other properties.
    #[wasm_bindgen(is_type_of = { role: "user", content: any[], id, "content-type": string })]
    pub type Message;

    // Every type: the words, an array, and a path as the class of its type.
    #[wasm_bindgen(
        is_type_of = { a: string, b: number, c: boolean, d: bigint, e: any[], f: unknown[] }
            | { g: js_sys::Date, h: Duration, i: AudioContext, j: js_sys::Array<JsValue> }
    )]
    pub type Kinds;

    // A union of types and of literals, which the property is read the once
    // for, under a name that no class of the test has.
    #[wasm_bindgen(is_type_of = { content: string | any[], at: "now" | number | null | Duration })]
    pub type Unions;

    #[wasm_bindgen(is_type_of = { content: Property | string })]
    pub type PropertyContent;
}

#[wasm_bindgen(raw_module = "./shapes.js")]
extern "C" {
    // Classes of the block's module: one of another name there, one in a
    // namespace of it and what it exports by default.
    #[wasm_bindgen(js_name = Shape)]
    pub type Figure;
    #[wasm_bindgen(js_namespace = shapes)]
    pub type Polygon<T>;
    #[wasm_bindgen(js_name = default)]
    pub type Canvas;

    #[wasm_bindgen(is_type_of = Figure & { sides: 4 })]
    pub type Square;

    // A class alone has an object type with no property: a path alone is a
    // Rust function.
    #[wasm_bindgen(is_type_of = Polygon<JsValue> & {})]
    pub type AnyPolygon;

    // A class of no module in a block with one, which exports a `Date`.
    #[wasm_bindgen(is_type_of = Canvas | js_sys::Date & { tagged: true })]
    pub type CanvasOrDate;

    // A property whose type is a class of the block's module, or a global
    // one.
    #[wasm_bindgen(is_type_of = { outline: Figure, inner: Polygon | Canvas | js_sys::Date })]
    pub type Outlined;
}

#[wasm_bindgen(inline_js = "export class Date {}")]
extern "C" {
    #[wasm_bindgen(js_name = Date)]
    pub type InlineDate;
}

#[wasm_bindgen]
extern "C" {
    // Classes of a module and of an `inline_js` in a block with neither.
    #[wasm_bindgen(is_type_of = Figure & { sides: 3 } | self::InlineDate)]
    pub type Triangle;

    #[wasm_bindgen(is_type_of = { outline: Figure | self::InlineDate })]
    pub type Dated;
}

// One name, and one test, in two modules: two classes.
pub mod a {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(raw_module = "./a.js")]
    extern "C" {
        pub type Widget;
    }

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(is_type_of = Widget & {})]
        pub type AnyWidget;

        #[wasm_bindgen(is_type_of = { part: Widget })]
        pub type OfWidget;
    }

    // One enum, and one test of a variant, in two modules: two classes.
    #[wasm_bindgen(js_name = "PartA")]
    pub enum Part {
        #[wasm_bindgen(is_type_of = Widget & {})]
        Widget(Widget),
        Other(JsValue),
    }

    #[wasm_bindgen(js_name = "read_part_a")]
    pub fn read_part(value: Part) -> bool {
        matches!(value, Part::Widget(_))
    }
}

pub mod b {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(raw_module = "./b.js")]
    extern "C" {
        pub type Widget;
    }

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(is_type_of = Widget & {})]
        pub type AnyWidget;

        #[wasm_bindgen(is_type_of = { part: Widget })]
        pub type OfWidget;
    }

    // One enum, and one test of a variant, in two modules: two classes.
    #[wasm_bindgen(js_name = "PartB")]
    pub enum Part {
        #[wasm_bindgen(is_type_of = Widget & {})]
        Widget(Widget),
        Other(JsValue),
    }

    #[wasm_bindgen(js_name = "read_part_b")]
    pub fn read_part(value: Part) -> bool {
        matches!(value, Part::Widget(_))
    }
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
// its type: one call into JS for each. A class it names is the path of an
// imported type, read where the enum is written: here of a module, of an
// `inline_js` and of another crate.
#[wasm_bindgen]
pub enum Sent {
    #[wasm_bindgen(is_type_of = { role: "user" | "system", content: any[] })]
    Message(Message),
    #[wasm_bindgen(is_type_of = Figure & { sides: 4 } | { outline: Figure | a::Widget })]
    Figure(Figure),
    #[wasm_bindgen(is_type_of = js_sys::Date & {} | { at: js_sys::Date | InlineDate })]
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
        + value.has_type::<Shorthand>() as u32
        + value.has_type::<Failed>() as u32
        + value.has_type::<Literals>() as u32
        + value.has_type::<Role>() as u32
        + value.has_type::<Elapsed>() as u32
        + value.has_type::<PropertyKind>() as u32
        + value.has_type::<Square>() as u32
        + value.has_type::<AnyPolygon>() as u32
        + value.has_type::<CanvasOrDate>() as u32
        + value.has_type::<Triangle>() as u32
        + value.has_type::<a::AnyWidget>() as u32
        + value.has_type::<b::AnyWidget>() as u32
        + value.has_type::<Message>() as u32
        + value.has_type::<Kinds>() as u32
        + value.has_type::<Unions>() as u32
        + value.has_type::<PropertyContent>() as u32
        + value.has_type::<Outlined>() as u32
        + value.has_type::<Dated>() as u32
        + value.has_type::<a::OfWidget>() as u32
        + value.has_type::<b::OfWidget>() as u32
        + value.has_type::<Object>() as u32
        + value.has_type::<AnyObject>() as u32
        + value.has_type::<AnyFunction>() as u32
        + value.has_type::<Key>() as u32
}
