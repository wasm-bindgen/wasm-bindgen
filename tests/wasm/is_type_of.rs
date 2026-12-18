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

    // A type of the name that the macro gives the type of what it describes
    // a program with.
    #[wasm_bindgen(js_name = Shape)]
    pub type _Section;

    #[wasm_bindgen(is_type_of = _Section & {})]
    pub type AnySection;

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

    fn type_test_value(name: &str) -> JsValue;
    fn type_test_reads() -> Vec<String>;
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

    // A name alone is a property that only has to be there.
    #[wasm_bindgen(is_type_of = { body, bodyUsed })]
    pub type Shorthand;

    #[wasm_bindgen(is_type_of = { "last-error", kind: "ok" | "fail"; type } | Shape & { sides })]
    pub type ShorthandMixed;
}

// One name, and one test, in two modules: each is of the class of the type
// of its own module.
pub mod a {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "tests/wasm/is_type_of.js")]
    extern "C" {
        #[wasm_bindgen(js_name = WidgetA)]
        pub type Widget;
    }

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(is_type_of = Widget & {})]
        pub type AnyWidget;
    }
}

pub mod b {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "tests/wasm/is_type_of.js")]
    extern "C" {
        #[wasm_bindgen(js_name = WidgetB)]
        pub type Widget;
    }

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(is_type_of = Widget & {})]
        pub type AnyWidget;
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
    assert!(has_type::<AnySection>("shape"));
    assert!(!has_type::<AnySection>("circle"));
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
}

#[wasm_bindgen_test]
fn global_class() {
    assert!(has_type::<AbortError>("abort"));
    assert!(!has_type::<AbortError>("error"));
    assert!(!has_type::<AbortError>("abortLike"));
    let abort = type_test_value("abort").dyn_into::<AbortError>().unwrap();
    assert_eq!(abort.message(), "aborted");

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
