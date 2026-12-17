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

    // Presence of properties, on a type that extends another.
    #[wasm_bindgen(extends = Stored, is_type_of = [body, bodyUsed])]
    pub type StoredBody;
    #[wasm_bindgen(method, getter)]
    fn body(this: &StoredBody) -> String;

    // Equality to a literal, and alternatives.
    #[wasm_bindgen(is_type_of = [kind = "ok"])]
    pub type Done;

    #[wasm_bindgen(is_type_of = [kind = "fail"] | [kind = "fatal", code = 1])]
    pub type Failed;

    #[wasm_bindgen(is_type_of = [count = 2, ratio = -1.5, ready = true, "last-error" = null])]
    pub type Literals;

    // Names that are no identifier in Rust or in JS, and a string to escape.
    #[wasm_bindgen(is_type_of = ["content-type", r#type, class = "x", "quo\"te" = "a\\b\"c",])]
    pub type Names;

    #[wasm_bindgen(is_type_of = [])]
    pub type AnyObject;

    // A class of the block's module, with and without properties.
    pub type Shape;
    #[wasm_bindgen(method, getter)]
    fn sides(this: &Shape) -> u32;

    #[wasm_bindgen(extends = Shape, is_type_of = Shape[sides = 4])]
    pub type Square;

    #[wasm_bindgen(is_type_of = Shape | Circle)]
    pub type ShapeOrCircle;

    #[wasm_bindgen(is_type_of = shapes.nested.Polygon[sides = 3])]
    pub type Triangle;

    #[wasm_bindgen(is_type_of = Halted[name = "Halted"])]
    pub type HaltedError;

    // The class of a test is not the class of the type, which the other
    // attributes of a type still name.
    #[wasm_bindgen(
        extends = Shape,
        js_namespace = shapes,
        js_name = Polygon,
        typescript_type = "Polygon",
        is_type_of = [sides]
    )]
    pub type Sided<T>;

    // The kind of value a property holds: what `typeof` tells, an array, and
    // an instance of a class of the block's module.
    #[wasm_bindgen(is_type_of = [content: string])]
    pub type StringContent;

    #[wasm_bindgen(is_type_of = [content: number])]
    pub type NumberContent;

    #[wasm_bindgen(is_type_of = [content: boolean])]
    pub type BooleanContent;

    #[wasm_bindgen(is_type_of = [content: bigint])]
    pub type BigIntContent;

    #[wasm_bindgen(is_type_of = [content: array])]
    pub type ArrayContent;

    #[wasm_bindgen(is_type_of = [content: Shape])]
    pub type ShapeContent;

    #[wasm_bindgen(is_type_of = [content: shapes.nested.Polygon])]
    pub type PolygonContent;

    // Every form of property in one list, under a class and without one.
    #[wasm_bindgen(
        is_type_of = Shape[sides = 4, tags: array, label]
            | [role = "user", content: array, id, "content-type": string, r#type: Circle]
    )]
    pub type Mixed;

    // The properties are tested in order, and none after one that fails.
    #[wasm_bindgen(is_type_of = [kind = "ok", content: string, after])]
    pub type Ordered;

    fn type_test_value(name: &str) -> JsValue;
    fn type_test_reads() -> Vec<String>;
    fn type_test_stored(name: &str) -> StoredUnion;
    fn type_test_outcome(name: &str) -> Outcome;
    fn type_test_figure(name: &str) -> Figure;
}

#[wasm_bindgen]
extern "C" {
    // A global class.
    #[wasm_bindgen(extends = js_sys::Error, is_type_of = Error[name = "AbortError"])]
    pub type AbortError;

    // A class that isn't defined fails its alternative alone.
    #[wasm_bindgen(is_type_of = TypeNotDefined[])]
    pub type NotDefined;

    #[wasm_bindgen(is_type_of = TypeNotDefined.Inner[kind = "ok"] | [kind = "fail"])]
    pub type NotDefinedOrFail;

    // A global class as the kind of a property.
    #[wasm_bindgen(is_type_of = [content: Date])]
    pub type DateContent;

    // A kind that is a class that isn't defined fails its alternative alone.
    #[wasm_bindgen(is_type_of = [content: TypeNotDefined])]
    pub type NotDefinedContent;

    #[wasm_bindgen(is_type_of = [content: TypeNotDefined.Inner] | [content: string])]
    pub type NotDefinedOrStringContent;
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
}

#[wasm_bindgen_test]
fn global_class() {
    assert!(has_type::<AbortError>("abort"));
    assert!(!has_type::<AbortError>("error"));
    assert!(!has_type::<AbortError>("abortLike"));
    let abort = type_test_value("abort").dyn_into::<AbortError>().unwrap();
    assert_eq!(abort.message(), "aborted");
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

/// The values whose `content` is of each kind, and of none.
const CONTENTS: [&str; 16] = [
    "contentString",
    "contentNumber",
    "contentBoolean",
    "contentBigInt",
    "contentArray",
    "contentShape",
    "contentPolygon",
    "contentDate",
    "contentNull",
    "contentUndefined",
    "contentObject",
    "contentStringObject",
    "contentArrayLike",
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
    // An object with a `length` is no array.
    has_content::<ArrayContent>(&["contentArray"]);
}

#[wasm_bindgen_test]
fn kind_class() {
    has_content::<ShapeContent>(&["contentShape"]);
    has_content::<PolygonContent>(&["contentPolygon"]);
    has_content::<DateContent>(&["contentDate"]);
}

#[wasm_bindgen_test]
fn kind_class_not_defined() {
    has_content::<NotDefinedContent>(&[]);
    has_content::<NotDefinedOrStringContent>(&["contentString"]);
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
    let reads = |name: &str| {
        let value = type_test_value(name);
        let has_type = value.has_type::<Ordered>();
        (has_type, type_test_reads().join(" "))
    };
    assert_eq!(reads("ordered"), (true, "kind content after".to_string()));
    assert_eq!(reads("orderedKind"), (false, "kind".to_string()));
    assert_eq!(reads("orderedContent"), (false, "kind content".to_string()));
    assert_eq!(
        reads("orderedAfter"),
        (false, "kind content after".to_string())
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
