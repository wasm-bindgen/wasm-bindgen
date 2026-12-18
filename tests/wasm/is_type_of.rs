use wasm_bindgen::convert::TryFromJsValue;
use wasm_bindgen::prelude::*;
use wasm_bindgen_test::*;

#[wasm_bindgen(module = "tests/wasm/is_type_of.js")]
extern "C" {
    // A Rust function, as ever.
    #[wasm_bindgen(is_type_of = JsValue::is_object)]
    pub type Stored;
    #[wasm_bindgen(method, getter)]
    fn key(this: &Stored) -> String;

    // Properties that only have to be there, on a type that extends another.
    #[wasm_bindgen(extends = Stored, is_type_of = { body: any, bodyUsed: unknown })]
    pub type StoredBody;
    #[wasm_bindgen(method, getter)]
    fn body(this: &StoredBody) -> String;

    // Equality to a literal, and alternatives.
    #[wasm_bindgen(is_type_of = { kind: "ok" })]
    pub type Done;

    #[wasm_bindgen(is_type_of = { kind: "fail" } | { kind: "fatal", code: 1 })]
    pub type Failed;

    #[wasm_bindgen(is_type_of = { count: 2, ratio: -1.5, ready: true, "last-error": null })]
    pub type Literals;

    // A union of literals, any of which the property is equal to, and
    // properties that each end in a `;`.
    #[wasm_bindgen(is_type_of = { kind: "ok" | "fail" })]
    pub type Settled;

    #[wasm_bindgen(is_type_of = { kind: "fatal"; code: 1 | "1" | null | false; })]
    pub type Fatal;

    // Names that are no identifier in Rust or in JS, and a string to escape.
    #[wasm_bindgen(
        is_type_of = { "content-type": any, type: any, class: "x", "quo\"te": "a\\b\"c", }
    )]
    pub type Names;

    // Names that are literals where they are no name, the first of them
    // ahead of every other property.
    #[wasm_bindgen(is_type_of = { true: any, false: 1, null: null })]
    pub type LiteralNames;

    #[wasm_bindgen(is_type_of = { null: any } | { false: "x", type: any })]
    pub type KeywordNames;

    #[wasm_bindgen(is_type_of = {})]
    pub type AnyObject;

    // A class is the path of an imported type: here of types of this block,
    // with and without properties.
    pub type Shape;
    #[wasm_bindgen(method, getter)]
    fn sides(this: &Shape) -> u32;

    #[wasm_bindgen(extends = Shape, is_type_of = Shape & { sides: 4 })]
    pub type Square;

    #[wasm_bindgen(is_type_of = Shape & {})]
    pub type AnyShape;

    // A type names its class whatever its own test is, and so its own: a
    // class that a property of its instances narrows.
    #[wasm_bindgen(js_name = Shape, is_type_of = FourSided & { sides: 4 })]
    pub type FourSided;

    #[wasm_bindgen(is_type_of = FourSided | Round)]
    pub type ShapeOrRound;

    #[cfg(any())]
    pub type NotCompiled;

    #[cfg(any())]
    #[wasm_bindgen(is_type_of = NotCompiled & { sides: 4 })]
    pub type OfNotCompiled;

    #[cfg(all())]
    #[cfg_attr(all(), cfg(not(any())))]
    #[wasm_bindgen(is_type_of = Shape & { sides: 4 })]
    pub type Compiled;

    // The class is what the declaration of the type says it is: of another
    // name in JS, in a namespace, or what the module exports by default.
    #[wasm_bindgen(js_name = Circle)]
    pub type Round;

    #[wasm_bindgen(is_type_of = Shape | Round)]
    pub type ShapeOrCircle;

    #[wasm_bindgen(js_namespace = ["shapes", "nested"], js_name = Polygon)]
    pub type NestedPolygon;

    #[wasm_bindgen(is_type_of = NestedPolygon & { sides: 3 })]
    pub type Triangle;

    pub type Halted;

    #[wasm_bindgen(is_type_of = Halted & { name: "Halted" })]
    pub type HaltedError;

    #[wasm_bindgen(js_name = default)]
    pub type Pentagon;
    #[wasm_bindgen(js_namespace = default, js_name = Circle)]
    pub type PentagonCircle;

    #[wasm_bindgen(is_type_of = PentagonCircle & {} | Pentagon & { sides: 5 })]
    pub type DefaultExport;

    // A generic type is of the one class whatever its arguments, and an
    // alias is of the class of its type.
    #[wasm_bindgen(js_namespace = shapes, js_name = Polygon)]
    pub type PolygonOf<T>;

    #[wasm_bindgen(is_type_of = PolygonOf & { sides: 4 } | PolygonOf<js_sys::Number> & { sides: 5 })]
    pub type FourOrFive;

    #[wasm_bindgen(is_type_of = AnyRound & {} | js_sys::Array<js_sys::JsString>)]
    pub type RoundOrArray;

    // A global class in a block with a `module`, which exports a `Date` of
    // its own: the class is that of the type, of another crate here.
    #[wasm_bindgen(is_type_of = js_sys::Date & { tagged: true })]
    pub type TaggedDate;

    // The class of a test is not the class of the type, which the other
    // attributes of a type still name.
    #[wasm_bindgen(
        extends = Shape,
        js_namespace = shapes,
        js_name = Polygon,
        typescript_type = "Polygon",
        is_type_of = { sides: any }
    )]
    pub type Sided<T>;

    // The properties are tested in order, none after one that fails, and
    // each is read the once, whatever the members of its type.
    #[wasm_bindgen(is_type_of = { kind: "done" | "ok", content: "hi" | 1, after: any })]
    pub type OrderedLiterals;

    // The type of value a property holds: what `typeof` tells, an array, and
    // an instance of the class of an imported type, here of this block.
    #[wasm_bindgen(is_type_of = { content: string })]
    pub type StringContent;

    #[wasm_bindgen(is_type_of = { content: number })]
    pub type NumberContent;

    #[wasm_bindgen(is_type_of = { content: boolean })]
    pub type BooleanContent;

    #[wasm_bindgen(is_type_of = { content: bigint })]
    pub type BigIntContent;

    #[wasm_bindgen(is_type_of = { content: any[] })]
    pub type ArrayContent;

    #[wasm_bindgen(is_type_of = { content: unknown[] })]
    pub type UnknownArrayContent;

    #[wasm_bindgen(is_type_of = { content: Shape })]
    pub type ShapeContent;

    // A type is its class as the type of a property too, whatever its own
    // test is.
    #[wasm_bindgen(is_type_of = { content: FourSided | number })]
    pub type FourSidedContent;

    #[cfg(any())]
    #[wasm_bindgen(is_type_of = { content: NotCompiled | string })]
    pub type NotCompiledContent;

    // A class in a namespace, and what the block's module exports by
    // default, each as its type is declared.
    #[wasm_bindgen(is_type_of = { content: NestedPolygon })]
    pub type PolygonContent;

    #[wasm_bindgen(is_type_of = { content: PentagonCircle | Pentagon })]
    pub type DefaultContent;

    // A global class of another crate, in a block whose module exports a
    // `Date` of its own, and a generic type, whose arguments are of no test.
    #[wasm_bindgen(is_type_of = { content: js_sys::Date })]
    pub type DateContent;

    #[wasm_bindgen(is_type_of = { content: ::js_sys::Array<js_sys::JsString> | PolygonOf<Shape> })]
    pub type ArrayClassContent;

    // A union of types, of literals too, any of which the property is of.
    #[wasm_bindgen(is_type_of = { content: string | any[] })]
    pub type StringOrArrayContent;

    #[wasm_bindgen(is_type_of = { content: "hi" | number | null })]
    pub type LiteralOrNumberContent;

    #[wasm_bindgen(is_type_of = { content: Shape | self::NestedPolygon | bigint | false })]
    pub type ClassOrBigIntContent;

    // Every form of property in one object type, under a class and without
    // one.
    #[wasm_bindgen(
        is_type_of = Shape & { sides: 4, tags: any[], label }
            | { role: "user", content: any[], id, "content-type": string, type: Round }
    )]
    pub type Mixed;

    // The properties are tested in order, and none after one that fails.
    #[wasm_bindgen(is_type_of = { kind: "ok", content: string, after: any })]
    pub type Ordered;

    // A property whose type is a union is read the once.
    #[wasm_bindgen(is_type_of = { kind: "ok", content: string | any[] | Shape, after })]
    pub type OrderedUnion;

    // Two types that a message with any `content` passes the test of.
    #[wasm_bindgen(is_type_of = { role, content })]
    pub type ItemMessage;
    #[wasm_bindgen(method, getter)]
    fn content(this: &ItemMessage) -> js_sys::Array;

    #[wasm_bindgen(is_type_of = { role: any, content: any })]
    pub type EasyMessage;
    #[wasm_bindgen(method, getter)]
    fn content(this: &EasyMessage) -> JsValue;

    fn type_test_value(name: &str) -> JsValue;
    fn type_test_content(content: JsValue) -> JsValue;
    fn type_test_reads() -> Vec<String>;
    fn type_test_send_item(name: &str) -> SendItem;
    fn type_test_send_item_option(name: &str) -> Option<SendItem>;
    async fn type_test_send_item_async(name: &str) -> SendItem;
    #[wasm_bindgen(catch)]
    async fn type_test_send_item_caught(name: &str) -> Result<SendItem, JsValue>;
    fn type_test_send_item_export(name: &str) -> String;
    fn type_test_send_item_option_export(name: &str) -> Option<String>;
    fn type_test_send_items(names: Vec<String>) -> Vec<SendItem>;
    fn type_test_send_items_export(names: Vec<String>) -> Vec<String>;
    fn type_test_tested(name: &str) -> Tested;
    fn type_test_classed(value: JsValue) -> Classed;
    fn type_test_stored(name: &str) -> StoredUnion;
    fn type_test_outcome(name: &str) -> Outcome;
    fn type_test_figure(name: &str) -> Figure;
}

pub type AnyRound = Round;

// The same global class in a block with a `raw_module` and in one with an
// `inline_js`, neither of which it is imported from.
#[wasm_bindgen(raw_module = "./tests/wasm/is_type_of.js")]
extern "C" {
    #[wasm_bindgen(is_type_of = js_sys::Date & { tagged: true })]
    pub type RawTaggedDate;
}

#[wasm_bindgen(inline_js = "export class Date {} export class Inline {} \
                            export function type_test_inline() { return new Inline(); }")]
extern "C" {
    #[wasm_bindgen(is_type_of = ::js_sys::Date & { tagged: true })]
    pub type InlineTaggedDate;

    pub type Inline;
    fn type_test_inline() -> JsValue;
}

#[wasm_bindgen(module = "/tests/wasm/is_type_of_local.js")]
extern "C" {
    pub type Local;
    fn type_test_local() -> JsValue;
}

#[wasm_bindgen]
extern "C" {
    // A global class, of another crate.
    #[wasm_bindgen(extends = js_sys::Error, is_type_of = js_sys::Error & { name: "AbortError" })]
    pub type AbortError;

    // Classes of a module, of an `inline_js` and of a local file, in a block
    // with no `module`.
    #[wasm_bindgen(is_type_of = Shape & { sides: 4 } | self::Round)]
    pub type SquareOrCircle;

    #[wasm_bindgen(is_type_of = Inline | Local)]
    pub type InlineOrLocal;

    // A class under one of its vendor prefixes.
    #[wasm_bindgen(vendor_prefix = webkit)]
    pub type TypeTestPrefixed;

    #[wasm_bindgen(is_type_of = TypeTestPrefixed & { kind: "ok" })]
    pub type PrefixedOk;

    // A class that isn't defined fails its alternative alone.
    pub type TypeNotDefined;
    #[wasm_bindgen(js_namespace = TypeNotDefined, js_name = Inner)]
    pub type TypeNotDefinedInner;

    #[wasm_bindgen(is_type_of = TypeNotDefined & {})]
    pub type NotDefined;

    #[wasm_bindgen(is_type_of = TypeNotDefinedInner & { kind: "ok" } | { kind: "fail" })]
    pub type NotDefinedOrFail;

    // A class of the name that the JS of a test holds a property under.
    #[wasm_bindgen(js_name = property)]
    pub type Property;

    #[wasm_bindgen(is_type_of = Property & { kind: "ok" | "fail" })]
    pub type PropertyClass;

    // And of the name that it holds its result under.
    #[wasm_bindgen(js_name = result)]
    pub type ResultNamed;

    #[wasm_bindgen(is_type_of = ResultNamed & { kind: "ok" | "fail" } | Property & { kind: "ok" })]
    pub type ResultClass;

    #[wasm_bindgen(is_type_of = { content: Property | string })]
    pub type PropertyContent;

    #[wasm_bindgen(is_type_of = { content: ResultNamed | Property | string })]
    pub type ResultContent;

    // Classes of a module, of an `inline_js` and of a local file as the type
    // of a property, in a block with no `module`, and one under a vendor
    // prefix.
    #[wasm_bindgen(is_type_of = { content: Shape | Inline | Local })]
    pub type ModuleContent;

    #[wasm_bindgen(is_type_of = { content: TypeTestPrefixed })]
    pub type PrefixedContent;

    // A class that isn't defined fails its alternative alone, as the type of
    // a property too.
    #[wasm_bindgen(is_type_of = { content: TypeNotDefined })]
    pub type NotDefinedContent;

    #[wasm_bindgen(is_type_of = { content: TypeNotDefinedInner } | { content: string })]
    pub type NotDefinedOrStringContent;

    // In a union, it fails the alternative of a property that no member
    // ahead of it is the type of.
    #[wasm_bindgen(is_type_of = { content: string | TypeNotDefined | number })]
    pub type StringOrNotDefinedContent;

    // A name alone is a property that only has to be there.
    #[wasm_bindgen(is_type_of = { body, bodyUsed })]
    pub type Shorthand;

    #[wasm_bindgen(is_type_of = { "last-error", kind: "ok" | "fail"; type } | Shape & { sides })]
    pub type ShorthandMixed;

    #[wasm_bindgen(is_type_of = { body, content: any[] | js_sys::Date, bodyUsed })]
    pub type ShorthandContent;
}

// A type named as a word of a test is: the word alone is the word, and a
// path is the type.
pub mod words {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "tests/wasm/is_type_of.js")]
    extern "C" {
        #[allow(non_camel_case_types)]
        #[wasm_bindgen(js_name = Circle)]
        pub type string<T>;

        #[wasm_bindgen(is_type_of = { content: string })]
        pub type WordContent;

        #[wasm_bindgen(is_type_of = { content: self::string })]
        pub type PathContent;

        #[wasm_bindgen(is_type_of = { content: number | string<JsValue> })]
        pub type ArgumentsContent;
    }
}

// One name, and one test, in two modules: each is of the class of the type
// of its own module.
pub mod a {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "tests/wasm/is_type_of.js")]
    extern "C" {
        #[wasm_bindgen(js_name = WidgetA)]
        pub type Widget;

        #[wasm_bindgen(js_name = type_test_value)]
        pub fn part(name: &str) -> Part;
    }

    // The test of a variant too, of an enum of the one name.
    #[wasm_bindgen(private)]
    pub enum Part {
        #[wasm_bindgen(is_type_of = Widget & {} | { content: Widget })]
        Widget(JsValue),
        Other(JsValue),
    }

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(is_type_of = Widget & {})]
        pub type AnyWidget;

        #[wasm_bindgen(is_type_of = { content: Widget })]
        pub type WidgetContent;
    }
}

pub mod b {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "tests/wasm/is_type_of.js")]
    extern "C" {
        #[wasm_bindgen(js_name = WidgetB)]
        pub type Widget;

        #[wasm_bindgen(js_name = type_test_value)]
        pub fn part(name: &str) -> Part;
    }

    // The test of a variant too, of an enum of the one name.
    #[wasm_bindgen(private)]
    pub enum Part {
        #[wasm_bindgen(is_type_of = Widget & {} | { content: Widget })]
        Widget(JsValue),
        Other(JsValue),
    }

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(is_type_of = Widget & {})]
        pub type AnyWidget;

        #[wasm_bindgen(is_type_of = { content: Widget })]
        pub type WidgetContent;
    }
}

// The first variant extends the last, which takes whatever is left.
#[wasm_bindgen(private, fallback)]
pub enum StoredUnion {
    StoredBody(StoredBody),
    Stored(Stored),
}

#[wasm_bindgen(private)]
pub enum Outcome {
    Done(Done),
    Failed(Failed),
    Text(String),
}

// A test under `fallback` is still run for a variant that isn't the last.
#[wasm_bindgen(private, fallback)]
pub enum Figure {
    Square(Square),
    Triangle(Triangle),
    Sided(Sided),
    Other(JsValue),
}

// A variant with a test of its own is read by it, and not by the test of its
// type, which here both types pass.
#[wasm_bindgen(private)]
pub enum SendItem {
    #[wasm_bindgen(is_type_of = { role: "user" | "system", content: any[] })]
    Message(ItemMessage),
    Easy(EasyMessage),
}

impl SendItem {
    fn variant(&self) -> &'static str {
        match self {
            SendItem::Message(message) => {
                assert!(message.content().is_array());
                "Message"
            }
            SendItem::Easy(_) => "Easy",
        }
    }
}

#[wasm_bindgen]
pub fn type_test_send_item_variant(item: SendItem) -> String {
    item.variant().to_string()
}

#[wasm_bindgen]
pub fn type_test_send_item_option_variant(item: Option<SendItem>) -> Option<String> {
    item.map(|item| item.variant().to_string())
}

#[wasm_bindgen]
pub fn type_test_send_item_variants(items: Vec<SendItem>) -> Vec<String> {
    items
        .iter()
        .map(|item| item.variant().to_string())
        .collect()
}

// A union read as a variant of another.
#[wasm_bindgen(private)]
pub enum Sent {
    Item(SendItem),
    Count(f64),
}

// The test of a variant is in place of that of its type, which a value read
// as the variant need not pass. A variant without one is read as ever, and
// so is the last under `fallback`.
#[wasm_bindgen(private, fallback)]
pub enum Tested {
    Loading = "loading",
    #[wasm_bindgen(is_type_of = { kind: "square" })]
    Square(Shape),
    // A class of a variant's test is the path of an imported type, as that
    // of a type's test is: here of another crate.
    #[wasm_bindgen(is_type_of = js_sys::Error & { name: string, code: number })]
    Coded(js_sys::Error),
    // One that isn't defined fails its alternative alone.
    #[wasm_bindgen(
        is_type_of = TypeNotDefined & {} | { content: TypeNotDefined } | { content: bigint }
    )]
    BigInt(JsValue),
    // A Rust function, as on a type.
    #[wasm_bindgen(is_type_of = JsValue::is_string)]
    Text(JsValue),
    #[wasm_bindgen(is_type_of = |value| value.as_f64().is_some_and(|n| n > 0.0))]
    Positive(js_sys::Number),
    Done(Done),
    Other(JsValue),
}

// The paths of a variant's test are read where the enum is written, which is
// in no `extern` block: classes of a module, in a namespace of it, of an
// `inline_js`, of a local file, under a vendor prefix and of another crate.
#[wasm_bindgen(private)]
pub enum Classed {
    #[wasm_bindgen(is_type_of = Shape & { sides: 4 })]
    Square(Shape),
    #[wasm_bindgen(is_type_of = self::NestedPolygon | AnyRound | { content: Round })]
    Curved(JsValue),
    #[wasm_bindgen(is_type_of = Inline | { content: Local | Inline })]
    Snippet(JsValue),
    #[wasm_bindgen(is_type_of = js_sys::Date & { tagged: true } | { content: ::js_sys::Date })]
    Dated(JsValue),
    #[wasm_bindgen(is_type_of = TypeTestPrefixed & {} | words::string<JsValue>)]
    Prefixed(JsValue),
    Text(String),
}

// A type is its class in the test of a variant too, whatever its own test
// is.
#[wasm_bindgen(private)]
pub enum OfTested {
    #[wasm_bindgen(is_type_of = FourSided | { content: FourSided })]
    Shape(JsValue),
    Other(JsValue),
}

fn has_type<T: JsCast>(name: &str) -> bool {
    let value = type_test_value(name);
    let has_type = value.has_type::<T>();
    assert_eq!(T::is_type_of(&value), has_type, "is_type_of of {name}");
    assert_eq!(
        value.dyn_ref::<T>().is_some(),
        has_type,
        "dyn_ref of {name}"
    );
    assert_eq!(
        T::try_from_js_value_ref(&value).is_some(),
        has_type,
        "try_from_js_value_ref of {name}"
    );
    assert_eq!(
        value.dyn_into::<T>().is_ok(),
        has_type,
        "dyn_into of {name}"
    );
    has_type
}

const NON_OBJECTS: [&str; 5] = ["null", "undefined", "number", "string", "function"];

#[wasm_bindgen_test]
fn presence() {
    assert!(has_type::<StoredBody>("storedBody"));
    // `in` finds an inherited property, and one that is `undefined`.
    assert!(has_type::<StoredBody>("storedBodyInherited"));
    assert!(!has_type::<StoredBody>("stored"));
    assert!(!has_type::<StoredBody>("storedHalfBody"));
    for name in NON_OBJECTS {
        assert!(!has_type::<StoredBody>(name), "{name}");
    }

    let body = type_test_value("storedBody")
        .dyn_into::<StoredBody>()
        .unwrap();
    assert_eq!(body.body(), "text");
    assert_eq!(body.key(), "b");
}

#[wasm_bindgen_test]
fn equality() {
    assert!(has_type::<Done>("ok"));
    assert!(!has_type::<Done>("fail"));
    assert!(!has_type::<Done>("empty"));
    for name in NON_OBJECTS {
        assert!(!has_type::<Done>(name), "{name}");
    }

    assert!(has_type::<Literals>("literals"));
    assert!(!has_type::<Literals>("literalsCount"));
    assert!(!has_type::<Literals>("literalsRatio"));
    assert!(!has_type::<Literals>("literalsReady"));
    // A missing property is `undefined`, not `null`.
    assert!(!has_type::<Literals>("literalsLastError"));
}

#[wasm_bindgen_test]
fn union_of_literals() {
    assert!(has_type::<Settled>("ok"));
    assert!(has_type::<Settled>("fail"));
    assert!(!has_type::<Settled>("fatal"));
    assert!(!has_type::<Settled>("empty"));
    assert!(!has_type::<Settled>("throwingGetter"));
    for name in NON_OBJECTS {
        assert!(!has_type::<Settled>(name), "{name}");
    }

    for name in ["fatal", "fatalString", "fatalNull", "fatalFalse"] {
        assert!(has_type::<Fatal>(name), "{name}");
    }
    // A member is what the property is strictly equal to, and a missing
    // property is `undefined`.
    for name in ["fatalOther", "fatalZero", "fatalBare", "fail", "empty"] {
        assert!(!has_type::<Fatal>(name), "{name}");
    }
}

#[wasm_bindgen_test]
fn alternatives() {
    assert!(has_type::<Failed>("fail"));
    assert!(has_type::<Failed>("fatal"));
    assert!(!has_type::<Failed>("fatalOther"));
    assert!(!has_type::<Failed>("fatalString"));
    assert!(!has_type::<Failed>("ok"));
}

#[wasm_bindgen_test]
fn names() {
    assert!(has_type::<Names>("names"));
    assert!(!has_type::<Names>("namesQuote"));
    assert!(!has_type::<Names>("empty"));

    assert!(has_type::<LiteralNames>("literalNames"));
    assert!(!has_type::<LiteralNames>("literalNamesFalse"));
    assert!(!has_type::<LiteralNames>("empty"));
    assert!(has_type::<KeywordNames>("literalNames"));
    assert!(has_type::<KeywordNames>("keywordNames"));
    assert!(!has_type::<KeywordNames>("literalNamesFalse"));
    assert!(!has_type::<KeywordNames>("empty"));
}

#[wasm_bindgen_test]
fn any_object() {
    assert!(has_type::<AnyObject>("empty"));
    assert!(has_type::<AnyObject>("array"));
    assert!(has_type::<AnyObject>("throwingProxy"));
    // As `JsValue::is_object` has it, a function is no object.
    for name in NON_OBJECTS {
        assert!(!has_type::<AnyObject>(name), "{name}");
    }
}

#[wasm_bindgen_test]
fn class() {
    assert!(has_type::<Square>("square"));
    assert!(!has_type::<Square>("shape"));
    assert!(!has_type::<Square>("squareLike"));
    assert!(!has_type::<Square>("polygon"));
    for name in NON_OBJECTS {
        assert!(!has_type::<Square>(name), "{name}");
    }
    let square = type_test_value("square").dyn_into::<Square>().unwrap();
    assert_eq!(square.sides(), 4);

    // A class alone, which an object type without properties is beside.
    assert!(has_type::<AnyShape>("shape"));
    assert!(has_type::<AnyShape>("square"));
    assert!(!has_type::<AnyShape>("squareLike"));
    assert!(!has_type::<AnyShape>("circle"));

    // The class of a type whose own test is in JS is its class all the
    // same, which `is_instance_of` is still the `instanceof` of.
    assert!(has_type::<FourSided>("square"));
    assert!(!has_type::<FourSided>("shape"));
    assert!(!has_type::<FourSided>("squareLike"));
    assert!(type_test_value("shape").is_instance_of::<FourSided>());
    assert!(!type_test_value("squareLike").is_instance_of::<FourSided>());
    assert!(has_type::<ShapeOrRound>("shape"));
    assert!(has_type::<ShapeOrRound>("circle"));
    assert!(!has_type::<ShapeOrRound>("squareLike"));
    assert!(has_type::<Compiled>("square"));
    assert!(!has_type::<Compiled>("shape"));

    assert!(has_type::<ShapeOrCircle>("shape"));
    assert!(has_type::<ShapeOrCircle>("circle"));
    assert!(!has_type::<ShapeOrCircle>("polygon"));
    assert!(!has_type::<ShapeOrCircle>("empty"));

    assert!(has_type::<Triangle>("triangle"));
    assert!(!has_type::<Triangle>("polygon"));
    assert!(!has_type::<Triangle>("shape"));

    assert!(has_type::<HaltedError>("halted"));
    assert!(!has_type::<HaltedError>("haltedOther"));
    assert!(!has_type::<HaltedError>("error"));

    assert!(has_type::<DefaultExport>("circle"));
    assert!(has_type::<DefaultExport>("pentagon"));
    assert!(!has_type::<DefaultExport>("polygon"));
    assert!(!has_type::<DefaultExport>("shape"));
}

#[wasm_bindgen_test]
fn generic_class() {
    assert!(has_type::<FourOrFive>("polygon"));
    assert!(has_type::<FourOrFive>("polygonFive"));
    assert!(!has_type::<FourOrFive>("triangle"));
    assert!(!has_type::<FourOrFive>("square"));

    // An array is an `Array` whatever it holds, and to this test whatever
    // `Array.isArray` says of what is no instance of it.
    assert!(has_type::<RoundOrArray>("circle"));
    assert!(has_type::<RoundOrArray>("array"));
    assert!(!has_type::<RoundOrArray>("arrayLike"));
    assert!(!has_type::<RoundOrArray>("shape"));
}

#[wasm_bindgen_test]
fn global_class_in_a_module_block() {
    for name in ["taggedDate", "date", "moduleDate", "empty"] {
        // The module's own `Date` is not the class.
        let tagged = name == "taggedDate";
        assert_eq!(has_type::<TaggedDate>(name), tagged, "{name}");
        assert_eq!(has_type::<RawTaggedDate>(name), tagged, "{name}");
        assert_eq!(has_type::<InlineTaggedDate>(name), tagged, "{name}");
    }
}

#[wasm_bindgen_test]
fn module_class_in_a_global_block() {
    assert!(has_type::<SquareOrCircle>("square"));
    assert!(has_type::<SquareOrCircle>("circle"));
    assert!(!has_type::<SquareOrCircle>("shape"));
    assert!(!has_type::<SquareOrCircle>("squareLike"));

    assert!(type_test_inline().has_type::<InlineOrLocal>());
    assert!(type_test_local().has_type::<InlineOrLocal>());
    assert!(!has_type::<InlineOrLocal>("shape"));
    assert!(!has_type::<InlineOrLocal>("empty"));
}

#[wasm_bindgen_test]
fn same_name_in_two_modules() {
    assert!(has_type::<a::AnyWidget>("widgetA"));
    assert!(!has_type::<a::AnyWidget>("widgetB"));
    assert!(has_type::<b::AnyWidget>("widgetB"));
    assert!(!has_type::<b::AnyWidget>("widgetA"));

    has_content::<a::WidgetContent>(&[]);
    has_content::<b::WidgetContent>(&[]);
    assert!(has_type::<a::WidgetContent>("contentWidgetA"));
    assert!(!has_type::<a::WidgetContent>("contentWidgetB"));
    assert!(has_type::<b::WidgetContent>("contentWidgetB"));
    assert!(!has_type::<b::WidgetContent>("contentWidgetA"));

    for name in ["widgetA", "contentWidgetA"] {
        assert!(matches!(a::part(name), a::Part::Widget(_)), "{name}");
        assert!(matches!(b::part(name), b::Part::Other(_)), "{name}");
        let value = type_test_value(name);
        assert!(matches!(
            a::Part::try_from_js_value(value.clone()),
            Ok(a::Part::Widget(_))
        ));
        assert!(matches!(
            b::Part::try_from_js_value(value),
            Ok(b::Part::Other(_))
        ));
    }
    for name in ["widgetB", "contentWidgetB"] {
        assert!(matches!(a::part(name), a::Part::Other(_)), "{name}");
        assert!(matches!(b::part(name), b::Part::Widget(_)), "{name}");
        let value = type_test_value(name);
        assert!(matches!(
            a::Part::try_from_js_value(value.clone()),
            Ok(a::Part::Other(_))
        ));
        assert!(matches!(
            b::Part::try_from_js_value(value),
            Ok(b::Part::Widget(_))
        ));
    }
}

#[wasm_bindgen_test]
fn shorthand() {
    assert!(has_type::<Shorthand>("storedBody"));
    assert!(has_type::<Shorthand>("storedBodyInherited"));
    assert!(!has_type::<Shorthand>("storedHalfBody"));
    for name in NON_OBJECTS {
        assert!(!has_type::<Shorthand>(name), "{name}");
    }

    assert!(has_type::<ShorthandMixed>("shorthand"));
    assert!(!has_type::<ShorthandMixed>("shorthandKind"));
    assert!(!has_type::<ShorthandMixed>("shorthandType"));
    assert!(has_type::<ShorthandMixed>("shape"));
    assert!(!has_type::<ShorthandMixed>("squareLike"));

    assert!(has_type::<ShorthandContent>("bodyArray"));
    assert!(has_type::<ShorthandContent>("bodyDate"));
    assert!(!has_type::<ShorthandContent>("bodyString"));
    assert!(!has_type::<ShorthandContent>("bodyUnused"));
    assert!(!has_type::<ShorthandContent>("contentArray"));
}

#[wasm_bindgen_test]
fn global_class() {
    assert!(has_type::<AbortError>("abort"));
    assert!(!has_type::<AbortError>("error"));
    assert!(!has_type::<AbortError>("abortLike"));
    let abort = type_test_value("abort").dyn_into::<AbortError>().unwrap();
    assert_eq!(abort.message(), "aborted");

    has_content::<PropertyContent>(&["contentString"]);
    assert!(has_type::<PropertyContent>("contentProperty"));
    has_content::<ResultContent>(&["contentString"]);
    assert!(has_type::<ResultContent>("contentProperty"));
    assert!(has_type::<ResultContent>("contentResult"));
    assert!(has_type::<PropertyClass>("propertyOk"));
    assert!(!has_type::<PropertyClass>("propertyDone"));
    assert!(has_type::<ResultClass>("resultOk"));
    assert!(!has_type::<ResultClass>("resultDone"));
    assert!(has_type::<ResultClass>("propertyOk"));
    assert!(!has_type::<ResultClass>("propertyDone"));
    assert!(!has_type::<PropertyClass>("ok"));

    assert!(has_type::<PrefixedOk>("prefixedOk"));
    assert!(!has_type::<PrefixedOk>("prefixedDone"));
    assert!(!has_type::<PrefixedOk>("ok"));
}

#[wasm_bindgen_test]
fn class_not_defined() {
    for name in ["empty", "ok", "shape", "null", "function"] {
        assert!(!has_type::<NotDefined>(name), "{name}");
    }
    assert!(!has_type::<NotDefinedOrFail>("ok"));
    assert!(has_type::<NotDefinedOrFail>("fail"));
}

#[wasm_bindgen_test]
fn read_that_throws() {
    assert!(!has_type::<Done>("throwingGetter"));
    assert!(!has_type::<Done>("throwingProxy"));
    assert!(!has_type::<StoredBody>("throwingProxy"));
    assert!(!has_type::<Square>("throwingProxy"));
    // The alternatives after one that throws are still tried, and throw too.
    assert!(!has_type::<Failed>("throwingGetter"));
}

/// What a test reads of a value that records it, and whether the value is of
/// the type.
fn reads<T: JsCast>(name: &str) -> (bool, String) {
    let value = type_test_value(name);
    let has_type = value.has_type::<T>();
    (has_type, type_test_reads().join(" "))
}

#[wasm_bindgen_test]
fn in_order() {
    let all = "kind content after".to_string();
    assert_eq!(reads::<OrderedLiterals>("ordered"), (true, all.clone()));
    assert_eq!(
        reads::<OrderedLiterals>("orderedContent"),
        (true, all.clone())
    );
    assert_eq!(reads::<OrderedLiterals>("orderedAfter"), (false, all));
    assert_eq!(
        reads::<OrderedLiterals>("orderedKind"),
        (false, "kind".to_string())
    );
    assert_eq!(
        reads::<OrderedLiterals>("orderedNull"),
        (false, "kind content".to_string())
    );
}

/// The values whose `content` is of each type, and of none.
const CONTENTS: [&str; 18] = [
    "contentString",
    "contentNumber",
    "contentBoolean",
    "contentBigInt",
    "contentArray",
    "contentShape",
    "contentPolygon",
    "contentDate",
    "contentModuleDate",
    "contentNull",
    "contentUndefined",
    "contentObject",
    "contentStringObject",
    "contentArrayLike",
    "contentNoPrototypeArray",
    "contentFunction",
    "empty",
    "contentThrows",
];

/// Asserts that of [`CONTENTS`], `T` is the type of `of` alone.
fn has_content<T: JsCast>(of: &[&str]) {
    for name in CONTENTS {
        assert_eq!(has_type::<T>(name), of.contains(&name), "{name}");
    }
    for name in NON_OBJECTS {
        assert!(!has_type::<T>(name), "{name}");
    }
    assert!(!has_type::<T>("throwingProxy"));
}

#[wasm_bindgen_test]
fn kind() {
    // A `String` object is no string, as `typeof` has it.
    has_content::<StringContent>(&["contentString"]);
    has_content::<NumberContent>(&["contentNumber"]);
    has_content::<BooleanContent>(&["contentBoolean"]);
    has_content::<BigIntContent>(&["contentBigInt"]);
    // An object with a `length` is no array, and an array of no prototype
    // is one.
    has_content::<ArrayContent>(&["contentArray", "contentNoPrototypeArray"]);
    has_content::<UnknownArrayContent>(&["contentArray", "contentNoPrototypeArray"]);
}

#[wasm_bindgen_test]
fn union_of_kinds() {
    has_content::<StringOrArrayContent>(&[
        "contentString",
        "contentArray",
        "contentNoPrototypeArray",
    ]);
    has_content::<LiteralOrNumberContent>(&["contentString", "contentNumber", "contentNull"]);
    assert!(!has_type::<LiteralOrNumberContent>("contentOtherString"));
    has_content::<ClassOrBigIntContent>(&[
        "contentShape",
        "contentPolygon",
        "contentBigInt",
        "contentBoolean",
    ]);
    assert!(!has_type::<ClassOrBigIntContent>("contentTrue"));
}

#[wasm_bindgen_test]
fn kind_class() {
    has_content::<ShapeContent>(&["contentShape"]);
    has_content::<FourSidedContent>(&["contentShape", "contentNumber"]);
    has_content::<PolygonContent>(&["contentPolygon"]);
    has_content::<DefaultContent>(&[]);
    assert!(has_type::<DefaultContent>("contentCircle"));
    assert!(has_type::<DefaultContent>("contentPentagon"));
    // The global `Date`, and not the one the module of the block exports.
    has_content::<DateContent>(&["contentDate"]);
    // `instanceof Array`, which an array of no prototype is not, and a
    // `Polygon` whatever the arguments of the type say it is of.
    has_content::<ArrayClassContent>(&["contentArray", "contentPolygon"]);
}

#[wasm_bindgen_test]
fn kind_class_of_a_module_in_a_global_block() {
    has_content::<ModuleContent>(&["contentShape"]);
    assert!(type_test_content(type_test_inline()).has_type::<ModuleContent>());
    assert!(type_test_content(type_test_local()).has_type::<ModuleContent>());

    has_content::<PrefixedContent>(&[]);
    assert!(has_type::<PrefixedContent>("contentPrefixed"));
}

#[wasm_bindgen_test]
fn kind_class_named_as_a_word() {
    has_content::<words::WordContent>(&["contentString"]);
    assert!(!has_type::<words::WordContent>("contentCircle"));
    has_content::<words::PathContent>(&[]);
    assert!(has_type::<words::PathContent>("contentCircle"));
    has_content::<words::ArgumentsContent>(&["contentNumber"]);
    assert!(has_type::<words::ArgumentsContent>("contentCircle"));
}

#[wasm_bindgen_test]
fn kind_class_not_defined() {
    has_content::<NotDefinedContent>(&[]);
    has_content::<NotDefinedOrStringContent>(&["contentString"]);
    // A number is no string, and is not held against a class that throws.
    has_content::<StringOrNotDefinedContent>(&["contentString"]);
}

#[wasm_bindgen_test]
fn kind_among_properties() {
    assert!(has_type::<Mixed>("mixedSquare"));
    assert!(!has_type::<Mixed>("mixedSquareSides"));
    assert!(!has_type::<Mixed>("mixedSquareTags"));
    assert!(!has_type::<Mixed>("mixedSquareLabel"));
    assert!(!has_type::<Mixed>("mixedSquareLike"));

    assert!(has_type::<Mixed>("mixedUser"));
    assert!(!has_type::<Mixed>("mixedUserRole"));
    assert!(!has_type::<Mixed>("mixedUserContent"));
    assert!(!has_type::<Mixed>("mixedUserId"));
    assert!(!has_type::<Mixed>("mixedUserContentType"));
    assert!(!has_type::<Mixed>("mixedUserType"));
    assert!(!has_type::<Mixed>("empty"));
}

#[wasm_bindgen_test]
fn kind_in_order() {
    let all = "kind content after".to_string();
    assert_eq!(reads::<Ordered>("ordered"), (true, all.clone()));
    assert_eq!(reads::<Ordered>("orderedAfter"), (false, all.clone()));
    assert_eq!(reads::<Ordered>("orderedKind"), (false, "kind".to_string()));
    assert_eq!(
        reads::<Ordered>("orderedContent"),
        (false, "kind content".to_string())
    );

    // Whichever member of a union the property is of, and if it is of none.
    for name in ["ordered", "orderedArray", "orderedShape"] {
        assert_eq!(reads::<OrderedUnion>(name), (true, all.clone()), "{name}");
    }
    for name in ["orderedContent", "orderedNull", "orderedAbsent"] {
        assert_eq!(
            reads::<OrderedUnion>(name),
            (false, "kind content".to_string()),
            "{name}"
        );
    }
    assert_eq!(
        reads::<OrderedUnion>("orderedKind"),
        (false, "kind".to_string())
    );
}

#[wasm_bindgen_test]
fn own_class() {
    // `is_instance_of` is the `instanceof` of the type's own class, which
    // `is_type_of` leaves as it is.
    let polygon = type_test_value("polygon");
    assert!(polygon.is_instance_of::<Sided>());
    assert!(polygon.has_type::<Sided>());
    assert!(polygon.has_type::<Sided<JsValue>>());

    let shape = type_test_value("shape");
    assert!(!shape.is_instance_of::<Sided>());
    assert!(has_type::<Sided>("shape"));
    assert!(has_type::<Sided<js_sys::Number>>("squareLike"));
    assert!(!has_type::<Sided>("circle"));

    assert!(!type_test_value("storedBody").is_instance_of::<StoredBody>());
    assert!(type_test_value("square").is_instance_of::<Shape>());
}

#[wasm_bindgen_test]
fn dynamic_union() {
    match type_test_stored("storedBody") {
        StoredUnion::StoredBody(body) => assert_eq!(body.body(), "text"),
        StoredUnion::Stored(_) => panic!("a body read as its parent"),
    }
    match type_test_stored("stored") {
        StoredUnion::Stored(stored) => assert_eq!(stored.key(), "a"),
        StoredUnion::StoredBody(_) => panic!("a parent read as a body"),
    }
    assert!(matches!(
        type_test_stored("storedHalfBody"),
        StoredUnion::Stored(_)
    ));
    assert!(matches!(
        StoredUnion::try_from_js_value(type_test_value("storedBody")),
        Ok(StoredUnion::StoredBody(_))
    ));
    assert!(matches!(
        StoredUnion::try_from_js_value(type_test_value("stored")),
        Ok(StoredUnion::Stored(_))
    ));

    assert!(matches!(type_test_outcome("ok"), Outcome::Done(_)));
    assert!(matches!(type_test_outcome("fail"), Outcome::Failed(_)));
    assert!(matches!(type_test_outcome("fatal"), Outcome::Failed(_)));
    assert!(matches!(type_test_outcome("string"), Outcome::Text(text) if text == "body"));
    assert!(Outcome::try_from_js_value(type_test_value("fatalOther")).is_err());
    assert!(Outcome::try_from_js_value(type_test_value("throwingGetter")).is_err());

    assert!(matches!(type_test_figure("square"), Figure::Square(_)));
    assert!(matches!(type_test_figure("triangle"), Figure::Triangle(_)));
    assert!(matches!(type_test_figure("shape"), Figure::Sided(_)));
    assert!(matches!(type_test_figure("polygon"), Figure::Sided(_)));
    assert!(matches!(type_test_figure("circle"), Figure::Other(_)));
    assert!(matches!(type_test_figure("null"), Figure::Other(_)));
}

/// The variant of [`SendItem`] that each of these values is.
const SEND_ITEMS: [(&str, &str); 6] = [
    ("messageUser", "Message"),
    ("messageSystem", "Message"),
    ("easyUser", "Easy"),
    // A role that no alternative of the variant's test has.
    ("easyAssistant", "Easy"),
    // A `content` that is no array, and one whose read throws.
    ("easyArrayLike", "Easy"),
    ("easyThrows", "Easy"),
];

#[wasm_bindgen_test]
fn variant_test() {
    for (name, variant) in SEND_ITEMS {
        // As what an import returns and as the argument of an export.
        assert_eq!(type_test_send_item(name).variant(), variant, "{name}");
        assert_eq!(type_test_send_item_export(name), variant, "{name}");
    }
    // Both types pass their own test of either value.
    for name in ["messageUser", "easyUser"] {
        assert!(has_type::<ItemMessage>(name));
        assert!(has_type::<EasyMessage>(name));
    }
}

#[wasm_bindgen_test]
fn variant_test_option() {
    for (name, variant) in SEND_ITEMS {
        let item = type_test_send_item_option(name);
        assert_eq!(item.map(|item| item.variant()), Some(variant), "{name}");
        assert_eq!(
            type_test_send_item_option_export(name).as_deref(),
            Some(variant),
            "{name}"
        );
    }
    assert!(type_test_send_item_option("undefined").is_none());
    assert_eq!(type_test_send_item_option_export("undefined"), None);
}

// Each element of a vector that crosses is read as a value on its own is.
#[wasm_bindgen_test]
fn variant_test_vec() {
    let names: Vec<_> = SEND_ITEMS
        .iter()
        .map(|(name, _)| name.to_string())
        .collect();
    let variants: Vec<_> = SEND_ITEMS.iter().map(|(_, variant)| *variant).collect();

    let items = type_test_send_items(names.clone());
    let read: Vec<_> = items.iter().map(|item| item.variant()).collect();
    assert_eq!(read, variants);
    assert_eq!(type_test_send_items_export(names), variants);
}

#[wasm_bindgen_test]
async fn variant_test_async() {
    for (name, variant) in SEND_ITEMS {
        let item = type_test_send_item_async(name).await;
        assert_eq!(item.variant(), variant, "{name}");
        let item = type_test_send_item_caught(name).await.unwrap();
        assert_eq!(item.variant(), variant, "{name}");
    }
}

#[wasm_bindgen_test]
fn variant_test_try_from_js_value() {
    for (name, variant) in SEND_ITEMS {
        let value = type_test_value(name);
        let item = SendItem::try_from_js_value_ref(&value).unwrap();
        assert_eq!(item.variant(), variant, "{name}");
        let item = SendItem::try_from_js_value(value.clone()).unwrap();
        assert_eq!(item.variant(), variant, "{name}");

        // As a variant of another union, an element and an optional value.
        match Sent::try_from_js_value(value.clone()) {
            Ok(Sent::Item(item)) => assert_eq!(item.variant(), variant, "{name}"),
            _ => panic!("{name} is no item"),
        }
        let items = js_sys::Array::of2(&value, &value);
        let items = Vec::<SendItem>::try_from_js_value(items.into()).unwrap();
        assert_eq!(items.len(), 2);
        assert!(items.iter().all(|item| item.variant() == variant), "{name}");
        let item = Option::<SendItem>::try_from_js_value(value).unwrap();
        assert_eq!(item.map(|item| item.variant()), Some(variant), "{name}");
    }

    // What passes neither the test of the one variant nor the type of the
    // other is no value of the union.
    for name in ["empty", "ok", "string", "null"] {
        assert!(
            SendItem::try_from_js_value(type_test_value(name)).is_err(),
            "{name}"
        );
    }
    assert!(matches!(
        Sent::try_from_js_value(type_test_value("number")),
        Ok(Sent::Count(1.0))
    ));
}

#[wasm_bindgen_test]
fn variant_test_in_place_of_type() {
    let tested = |name: &str| {
        let value = type_test_value(name);
        let tested = type_test_tested(name);
        // Read either way, a value is the one variant.
        let tried = Tested::try_from_js_value(value).ok().unwrap();
        assert_eq!(
            core::mem::discriminant(&tested),
            core::mem::discriminant(&tried),
            "{name}"
        );
        tested
    };

    assert!(matches!(tested("loading"), Tested::Loading));
    // No `Shape`, which the test of the variant doesn't ask for.
    match tested("squareKind") {
        Tested::Square(square) => {
            assert!(!square.has_type::<Shape>());
            assert_eq!(square.sides(), 4);
        }
        _ => panic!("no square"),
    }
    // A `Shape`, which the test of the variant doesn't pass.
    assert!(matches!(tested("square"), Tested::Other(_)));

    assert!(matches!(tested("coded"), Tested::Coded(error) if error.message() == "coded"));
    assert!(matches!(tested("error"), Tested::Other(_)));
    assert!(matches!(tested("codedLike"), Tested::Other(_)));

    assert!(matches!(tested("contentBigInt"), Tested::BigInt(_)));
    assert!(matches!(tested("contentNumber"), Tested::Other(_)));

    assert!(matches!(tested("string"), Tested::Text(text) if text == "body"));
    assert!(matches!(tested("number"), Tested::Positive(n) if n == 1));
    assert!(matches!(tested("negative"), Tested::Other(_)));

    // A variant with no test of its own, and the last, which takes the rest.
    assert!(matches!(tested("ok"), Tested::Done(_)));
    assert!(matches!(tested("fail"), Tested::Other(_)));
    assert!(matches!(tested("throwingProxy"), Tested::Other(_)));
    assert!(matches!(tested("null"), Tested::Other(_)));
}

#[wasm_bindgen_test]
fn variant_test_class() {
    let classed = |value: JsValue| {
        let classed = type_test_classed(value.clone());
        // Read either way, a value is the one variant.
        let tried = Classed::try_from_js_value(value).ok().unwrap();
        assert_eq!(
            core::mem::discriminant(&classed),
            core::mem::discriminant(&tried)
        );
        classed
    };
    let named = |name: &str| classed(type_test_value(name));

    // Classes of the module that the types are declared in.
    assert!(matches!(named("square"), Classed::Square(square) if square.sides() == 4));
    assert!(matches!(named("polygon"), Classed::Curved(_)));
    assert!(matches!(named("circle"), Classed::Curved(_)));
    assert!(matches!(named("contentCircle"), Classed::Curved(_)));
    // Of an `inline_js` and of a local file.
    assert!(matches!(classed(type_test_inline()), Classed::Snippet(_)));
    assert!(matches!(
        classed(type_test_content(type_test_local())),
        Classed::Snippet(_)
    ));
    assert!(matches!(
        classed(type_test_content(type_test_inline())),
        Classed::Snippet(_)
    ));
    // The global `Date`, and not the one that the module exports.
    assert!(matches!(named("taggedDate"), Classed::Dated(_)));
    assert!(matches!(named("contentDate"), Classed::Dated(_)));
    assert!(matches!(named("prefixedOk"), Classed::Prefixed(_)));
    assert!(matches!(named("string"), Classed::Text(text) if text == "body"));

    let of_tested = |name: &str| OfTested::try_from_js_value(type_test_value(name)).ok();
    assert!(matches!(of_tested("shape"), Some(OfTested::Shape(_))));
    assert!(matches!(
        of_tested("contentShape"),
        Some(OfTested::Shape(_))
    ));
    assert!(matches!(of_tested("squareLike"), Some(OfTested::Other(_))));

    // What passes the test of no variant is no value of the union.
    for name in [
        "shape",
        "squareLike",
        "date",
        "moduleDate",
        "contentModuleDate",
        "contentShape",
        "empty",
        "null",
        "throwingProxy",
    ] {
        assert!(
            Classed::try_from_js_value(type_test_value(name)).is_err(),
            "{name}"
        );
    }
    assert!(Classed::try_from_js_value(type_test_local()).is_err());
}
