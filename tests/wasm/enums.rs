use self::inner::ColorWithCustomValues;
use wasm_bindgen::prelude::*;
use wasm_bindgen_test::*;

#[wasm_bindgen(module = "tests/wasm/enums.js")]
extern "C" {
    fn js_c_style_enum();
    fn js_c_style_enum_with_custom_values();
    fn js_handle_optional_enums(x: Option<Color>) -> Option<Color>;
    fn js_expect_enum(x: Color, y: Option<Color>);
    fn js_expect_enum_none(x: Option<Color>);
    fn js_renamed_enum(b: RenamedEnum);
    fn js_enum_with_error_variant();
    fn js_numeric_enum_abi();
    fn js_echo_signed_enum(e: SignedEnum) -> SignedEnum;
    fn js_echo_unsigned_top_enum(e: UnsignedTopEnum) -> UnsignedTopEnum;

    pub type FooCase;
    #[wasm_bindgen(js_name = makeFoo)]
    fn make_foo() -> FooCase;

    // Round-trip helpers: each calls the corresponding exported Rust
    // function from JS, forcing the value to cross the wasm/JS boundary
    // and exercising the dynamic-union dispatcher in `from_abi`.
    fn js_string_enum_fallback_roundtrip(e: StringEnumWithFallback) -> StringEnumWithFallback;
    fn js_nested_union_roundtrip(o: OuterUnion) -> OuterUnion;
    fn js_optional_union_roundtrip(o: Option<OuterUnion>) -> Option<OuterUnion>;
    fn js_fallback_union_roundtrip(u: FallbackUnion) -> FallbackUnion;
    fn js_shade_union_roundtrip(u: ShadeUnion) -> ShadeUnion;
    fn js_union_vec_roundtrip(v: Vec<StringEnumWithFallback>) -> Vec<StringEnumWithFallback>;
    fn js_union_list() -> Vec<StringEnumWithFallback>;
    #[wasm_bindgen(catch)]
    fn js_outer_union_vec_len(with_bad_element: bool) -> Result<usize, JsValue>;
    #[wasm_bindgen(js_name = js_show)]
    fn js_show_union(u: &LentUnion) -> String;
    #[wasm_bindgen(js_name = js_show)]
    fn js_show_optional_union(u: Option<&LentUnion>) -> String;
    #[wasm_bindgen(js_name = js_show)]
    fn js_show_union_slice(v: &[LentUnion]) -> String;
    fn js_keep(v: &[LentUnion]);
    #[wasm_bindgen(js_name = js_show)]
    fn js_show_generic_union_slice(v: &[LentGenericUnion]) -> String;
    fn js_kept() -> String;

    // Async round-trip: imports an `async fn` returning a dynamic union,
    // exercising `Promise<Union>` resolution across the `JsFuture` seam.
    async fn js_async_union_roundtrip(o: OuterUnion) -> OuterUnion;

    // Same but with `catch`: the resolved success type is still `Union`,
    // wrapped in `Result<_, JsValue>` for the rejection path.
    #[wasm_bindgen(catch)]
    async fn js_async_union_result(o: OuterUnion) -> Result<OuterUnion, JsValue>;

    fn js_literal_enums();
    #[wasm_bindgen(js_name = js_describe_literal)]
    fn js_describe_mode(m: ModeKind) -> String;
    #[wasm_bindgen(js_name = js_describe_literal)]
    fn js_describe_digits(d: Option<DigitsKind>) -> String;
    #[wasm_bindgen(js_name = js_describe_literal)]
    fn js_describe_width(w: Width) -> String;
    #[wasm_bindgen(js_name = js_identity)]
    fn js_mode_from(v: &JsValue) -> ModeKind;
    #[wasm_bindgen(js_name = js_identity)]
    fn js_optional_digits_from(v: &JsValue) -> Option<DigitsKind>;
    fn js_width_roundtrip(w: Width) -> Width;
    fn js_optional_width_roundtrip(w: Option<Width>) -> Option<Width>;
    fn js_flag_roundtrip(f: Flag) -> Flag;
}

#[wasm_bindgen]
#[derive(PartialEq, Debug)]
pub enum Color {
    Green,
    Yellow,
    Red,
}

pub mod inner {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub enum ColorWithCustomValues {
        Green = 21,
        Yellow = 34,
        Red = 2,
    }
}

#[wasm_bindgen(js_name = JsRenamedEnum)]
#[derive(Copy, Clone)]
pub enum RenamedEnum {
    A = 10,
    B = 20,
}

#[wasm_bindgen]
pub fn enum_cycle(color: Color) -> Color {
    match color {
        Color::Green => Color::Yellow,
        Color::Yellow => Color::Red,
        Color::Red => Color::Green,
    }
}

#[wasm_bindgen]
pub fn enum_with_custom_values_cycle(color: ColorWithCustomValues) -> ColorWithCustomValues {
    match color {
        ColorWithCustomValues::Green => ColorWithCustomValues::Yellow,
        ColorWithCustomValues::Yellow => ColorWithCustomValues::Red,
        ColorWithCustomValues::Red => ColorWithCustomValues::Green,
    }
}

#[wasm_bindgen_test]
fn c_style_enum() {
    js_c_style_enum();
}

#[wasm_bindgen_test]
fn c_style_enum_with_custom_values() {
    js_c_style_enum_with_custom_values();
}

#[wasm_bindgen]
pub fn handle_optional_enums(x: Option<Color>) -> Option<Color> {
    x
}

#[wasm_bindgen]
#[derive(Copy, Clone)]
pub enum EnumWithErrorVariant {
    OK,
    Warning,
    Error,
}

#[wasm_bindgen_test]
fn test_optional_enums() {
    use self::Color::*;

    assert_eq!(js_handle_optional_enums(None), None);
    assert_eq!(js_handle_optional_enums(Some(Green)), Some(Green));
    assert_eq!(js_handle_optional_enums(Some(Yellow)), Some(Yellow));
    assert_eq!(js_handle_optional_enums(Some(Red)), Some(Red));
}

#[wasm_bindgen_test]
fn test_optional_enum_values() {
    use self::Color::*;

    js_expect_enum(Green, Some(Green));
    js_expect_enum(Yellow, Some(Yellow));
    js_expect_enum(Red, Some(Red));
    js_expect_enum_none(None);
}

#[wasm_bindgen_test]
fn test_renamed_enum() {
    js_renamed_enum(RenamedEnum::B);
}

#[wasm_bindgen_test]
fn test_enum_with_error_variant() {
    js_enum_with_error_variant();
}

#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SignedEnum {
    Min = -2147483648,
    Max = 2147483647,
}

#[wasm_bindgen]
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UnsignedTopEnum {
    Top = 4294967295,
}

#[wasm_bindgen]
pub fn signed_enum_flip(e: SignedEnum) -> SignedEnum {
    match e {
        SignedEnum::Min => SignedEnum::Max,
        SignedEnum::Max => SignedEnum::Min,
    }
}

#[wasm_bindgen]
pub fn unsigned_top_enum() -> UnsignedTopEnum {
    UnsignedTopEnum::Top
}

// A value from JS that is no discriminant, such as NaN or a fraction, throws
// rather than being coerced to one, and every discriminant crosses exactly.
#[wasm_bindgen_test]
fn test_numeric_enum_abi() {
    assert_eq!(js_echo_signed_enum(SignedEnum::Min), SignedEnum::Min);
    assert_eq!(
        js_echo_unsigned_top_enum(UnsignedTopEnum::Top),
        UnsignedTopEnum::Top
    );
    js_numeric_enum_abi();
}

#[wasm_bindgen_test]
fn test_numeric_enum_try_from_js_value() {
    use wasm_bindgen::convert::TryFromJsValue;

    for bad in [1.5, f64::NAN] {
        assert_eq!(Color::try_from_js_value_ref(&JsValue::from(bad)), None);
    }
    assert_eq!(Color::try_from_js_value_ref(&JsValue::from("1")), None);
    assert_eq!(
        Color::try_from_js_value_ref(&JsValue::from(1)),
        Some(Color::Yellow)
    );
    assert_eq!(
        SignedEnum::try_from_js_value_ref(&JsValue::from(-2147483648)),
        Some(SignedEnum::Min)
    );
    assert_eq!(
        UnsignedTopEnum::try_from_js_value_ref(&JsValue::from(u32::MAX)),
        Some(UnsignedTopEnum::Top)
    );
}

// Exported struct for testing enum variants
#[wasm_bindgen]
#[derive(PartialEq, Debug)]
pub struct Bar {
    value: u32,
}

#[wasm_bindgen]
impl Bar {
    #[wasm_bindgen(constructor)]
    pub fn new(value: u32) -> Bar {
        Bar { value }
    }

    #[wasm_bindgen(getter)]
    pub fn value(&self) -> u32 {
        self.value
    }
}

// A dynamic union mixing string literals, an exported struct, a c-style
// enum, an `Option<u32>`, and a `String` catch-all. Variant order matters
// since dispatch is in source order: narrower types come first, the
// `String` catch-all is last.
#[wasm_bindgen]
pub enum StringEnumWithFallback {
    Red = "red",
    Green = "green",
    Blue = "blue",
    AnotherOther(Bar),
    AnotherColor(Color),
    Wow(Option<u32>),
    Other(String),
}

#[wasm_bindgen]
pub fn string_enum_fallback_roundtrip(e: StringEnumWithFallback) -> StringEnumWithFallback {
    e
}

#[wasm_bindgen_test]
fn test_string_enum_with_fallback() {
    assert!(matches!(
        js_string_enum_fallback_roundtrip(StringEnumWithFallback::Red),
        StringEnumWithFallback::Red
    ));

    assert!(matches!(
        js_string_enum_fallback_roundtrip(StringEnumWithFallback::Green),
        StringEnumWithFallback::Green
    ));

    assert!(matches!(
        js_string_enum_fallback_roundtrip(StringEnumWithFallback::Blue),
        StringEnumWithFallback::Blue
    ));

    let bar = Bar::new(42);
    let result = js_string_enum_fallback_roundtrip(StringEnumWithFallback::AnotherOther(bar));

    assert!(matches!(result, StringEnumWithFallback::AnotherOther(ref b) if b.value() == 42));

    let result =
        js_string_enum_fallback_roundtrip(StringEnumWithFallback::AnotherColor(Color::Yellow));
    assert!(
        matches!(result, StringEnumWithFallback::AnotherColor(color) if color == Color::Yellow)
    );

    assert!(
        matches!(js_string_enum_fallback_roundtrip(StringEnumWithFallback::Other("custom".to_string())), StringEnumWithFallback::Other(s) if s == "custom")
    );

    assert!(
        matches!(js_string_enum_fallback_roundtrip(StringEnumWithFallback::Other("yellow".to_string())),
        StringEnumWithFallback::Other(s) if s == "yellow")
    );

    assert!(
        matches!(js_string_enum_fallback_roundtrip(StringEnumWithFallback::Wow(Some(42))),
        StringEnumWithFallback::Wow(Some(val)) if val == 42)
    );

    assert!(matches!(
        js_string_enum_fallback_roundtrip(StringEnumWithFallback::Wow(None)),
        StringEnumWithFallback::Wow(None)
    ));
}

#[wasm_bindgen]
pub fn union_vec_roundtrip(v: Vec<StringEnumWithFallback>) -> Vec<StringEnumWithFallback> {
    v
}

#[wasm_bindgen_test]
fn test_union_vec() {
    let list = js_union_list();
    assert!(matches!(
        &list[..],
        [
            StringEnumWithFallback::Green,
            StringEnumWithFallback::Other(s),
            StringEnumWithFallback::Wow(Some(7)),
        ] if s == "custom"
    ));
    let back = js_union_vec_roundtrip(vec![
        StringEnumWithFallback::Red,
        StringEnumWithFallback::AnotherColor(Color::Yellow),
        StringEnumWithFallback::Other("x".to_string()),
    ]);
    assert!(matches!(
        &back[..],
        [
            StringEnumWithFallback::Red,
            StringEnumWithFallback::AnotherColor(Color::Yellow),
            StringEnumWithFallback::Other(s),
        ] if s == "x"
    ));
    assert!(js_union_vec_roundtrip(Vec::new()).is_empty());
}

#[wasm_bindgen]
pub enum InnerUnion {
    Foo = "foo",
    Bar = "bar",
    Number(u32),
}

#[wasm_bindgen]
pub enum OuterUnion {
    Loading = "loading",
    Wrapped(InnerUnion),
    Bare(Bar),
}

#[wasm_bindgen]
pub fn nested_union_roundtrip(o: OuterUnion) -> OuterUnion {
    o
}

#[wasm_bindgen]
pub fn optional_union_roundtrip(o: Option<OuterUnion>) -> Option<OuterUnion> {
    o
}

#[wasm_bindgen]
pub fn outer_union_vec_len(v: Vec<OuterUnion>) -> usize {
    v.len()
}

#[wasm_bindgen_test]
fn test_union_vec_rejects_an_element() {
    assert_eq!(js_outer_union_vec_len(false).unwrap(), 3);
    // The elements after the rejected one are dropped with those before it.
    let live = wasm_bindgen::externref_heap_live_count();
    let rejected = js_outer_union_vec_len(true);
    assert!(rejected.is_err());
    drop(rejected);
    assert_eq!(wasm_bindgen::externref_heap_live_count(), live);
}

#[wasm_bindgen_test]
fn test_nested_union_roundtrip() {
    // Outer string-literal variant.
    assert!(matches!(
        js_nested_union_roundtrip(OuterUnion::Loading),
        OuterUnion::Loading
    ));

    // Nested inner string-literal variant: must dispatch through the outer
    // union into the inner union and recover the right inner variant.
    assert!(matches!(
        js_nested_union_roundtrip(OuterUnion::Wrapped(InnerUnion::Foo)),
        OuterUnion::Wrapped(InnerUnion::Foo)
    ));

    // Nested inner type variant.
    assert!(matches!(
        js_nested_union_roundtrip(OuterUnion::Wrapped(InnerUnion::Number(7))),
        OuterUnion::Wrapped(InnerUnion::Number(7))
    ));

    // Bare exported-struct variant (not nested).
    let bar = Bar::new(99);
    let result = js_nested_union_roundtrip(OuterUnion::Bare(bar));
    assert!(matches!(result, OuterUnion::Bare(b) if b.value() == 99));
}

#[wasm_bindgen_test]
fn test_optional_union_roundtrip() {
    assert!(js_optional_union_roundtrip(None).is_none());

    assert!(matches!(
        js_optional_union_roundtrip(Some(OuterUnion::Loading)),
        Some(OuterUnion::Loading)
    ));

    assert!(matches!(
        js_optional_union_roundtrip(Some(OuterUnion::Wrapped(InnerUnion::Bar))),
        Some(OuterUnion::Wrapped(InnerUnion::Bar))
    ));

    assert!(matches!(
        js_optional_union_roundtrip(Some(OuterUnion::Wrapped(InnerUnion::Number(42)))),
        Some(OuterUnion::Wrapped(InnerUnion::Number(42)))
    ));
}

// Each payload here can be lent, so the union can be.
#[wasm_bindgen]
pub enum LentUnion {
    Idle = "idle",
    Nested(InnerUnion),
    Tone(Shade),
    Level(Color),
    Maybe(Option<u32>),
    Handle(FooCase),
    Text(String),
}

#[wasm_bindgen_test]
fn test_lent_union() {
    let list = [
        LentUnion::Idle,
        LentUnion::Nested(InnerUnion::Foo),
        LentUnion::Nested(InnerUnion::Number(3)),
        LentUnion::Tone(Shade::Dark),
        LentUnion::Level(Color::Red),
        LentUnion::Maybe(Some(7)),
        LentUnion::Handle(make_foo()),
        LentUnion::Text("x".to_string()),
    ];
    let shown = r#"["idle","foo",3,"dark",2,7,{"type":"Foo","data":"test"},"x"]"#;
    let live = wasm_bindgen::externref_heap_live_count();
    assert_eq!(js_show_union_slice(&list), shown);
    assert_eq!(js_show_union_slice(&[]), "[]");
    assert_eq!(js_show_union(&list[6]), r#"{"type":"Foo","data":"test"}"#);
    assert_eq!(js_show_optional_union(Some(&list[7])), r#""x""#);
    assert_eq!(js_show_optional_union(None), "undefined");
    assert_eq!(wasm_bindgen::externref_heap_live_count(), live);

    // What JS is lent is its own to keep, and Rust's is untouched.
    js_keep(&list);
    assert_eq!(js_kept(), shown);
    assert!(matches!(&list[7], LentUnion::Text(s) if s == "x"));
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = Array)]
    type BoundedList<T: wasm_bindgen::convert::JsGeneric = JsValue>;
}

// A payload can also be the argument of another's bounded parameter.
#[wasm_bindgen]
pub enum LentGenericUnion {
    One(js_sys::Number),
    Many(BoundedList<js_sys::Number>),
}

#[wasm_bindgen_test]
fn test_lent_generic_union() {
    let many = js_sys::Array::of1(&JsValue::from(2));
    let list = [
        LentGenericUnion::One(js_sys::Number::from(1)),
        LentGenericUnion::Many(many.unchecked_into()),
    ];
    assert_eq!(js_show_generic_union_slice(&list), "[1,[2]]");
}

// `#[wasm_bindgen(fallback)]` makes the last tuple variant act as an
// unconditional catch-all. This is the supported pattern when the variant's
// payload type has no meaningful runtime check (e.g., interface-only
// imports).
#[wasm_bindgen(fallback)]
pub enum FallbackUnion {
    One = "one",
    Two = "two",
    Anything(FooCase),
}

#[wasm_bindgen]
pub fn fallback_union_roundtrip(u: FallbackUnion) -> FallbackUnion {
    u
}

#[wasm_bindgen_test]
fn test_fallback_union_roundtrip() {
    // Literal variants still take precedence over the fallback.
    assert!(matches!(
        js_fallback_union_roundtrip(FallbackUnion::One),
        FallbackUnion::One
    ));
    assert!(matches!(
        js_fallback_union_roundtrip(FallbackUnion::Two),
        FallbackUnion::Two
    ));

    // An interface-only imported value falls into `Anything` because
    // `instanceof FooCase` is meaningless and the variant is the fallback.
    let foo = make_foo();
    assert!(matches!(
        js_fallback_union_roundtrip(FallbackUnion::Anything(foo)),
        FallbackUnion::Anything(_)
    ));
}

#[wasm_bindgen]
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shade {
    Light = "light",
    Dark = "dark",
}

// A string enum payload is tested through its `TryFromJsValue` impl, which
// rejects unknown strings so they fall through to the `String` variant.
#[wasm_bindgen]
pub enum ShadeUnion {
    Shade(Shade),
    Other(String),
}

#[wasm_bindgen]
pub fn shade_union_roundtrip(u: ShadeUnion) -> ShadeUnion {
    u
}

#[wasm_bindgen_test]
fn test_string_enum_try_from_js_value() {
    use wasm_bindgen::convert::TryFromJsValue;

    assert_eq!(
        Shade::try_from_js_value(JsValue::from_str("dark")).ok(),
        Some(Shade::Dark)
    );
    assert!(Shade::try_from_js_value(JsValue::from_str("dim")).is_err());
    assert!(Shade::try_from_js_value(JsValue::from(1)).is_err());
}

#[wasm_bindgen_test]
fn test_string_enum_union_payload() {
    assert!(matches!(
        js_shade_union_roundtrip(ShadeUnion::Shade(Shade::Light)),
        ShadeUnion::Shade(Shade::Light)
    ));
    assert!(matches!(
        js_shade_union_roundtrip(ShadeUnion::Other("dim".to_string())),
        ShadeUnion::Other(s) if s == "dim"
    ));
}

// Verifies that an imported `async fn` returning a dynamic union resolves
// correctly: the JS-side `Promise<Union>` flows through `JsFuture` and the
// closure-shim's `from_abi` runs the union dispatcher. This case was
// missed when unions were originally added — the original
// `From<Promise<T>> for JsFuture<T>` impl required `T: JsGeneric`, which
// dynamic unions cannot satisfy because they are tagged Rust enums (not
// `#[repr(transparent)]` wrappers around `JsValue`). The bound has been
// loosened to `T: FromWasmAbi + 'static`, which is the actual minimum the
// closure shim needs.
#[wasm_bindgen]
pub async fn async_union_roundtrip(o: OuterUnion) -> OuterUnion {
    o
}

#[wasm_bindgen_test]
async fn test_async_union_roundtrip() {
    let bar = Bar::new(99);
    let result = js_async_union_roundtrip(OuterUnion::Bare(bar)).await;
    assert!(matches!(result, OuterUnion::Bare(b) if b.value() == 99));
}

// `catch` projects to `Result<Union, JsValue>` on the Rust side; the
// success type still flows through the same `JsFuture` seam.
#[wasm_bindgen_test]
async fn test_async_union_result_catch() {
    let res = js_async_union_result(OuterUnion::Wrapped(InnerUnion::Number(123))).await;
    assert!(matches!(
        res,
        Ok(OuterUnion::Wrapped(InnerUnion::Number(123)))
    ));
}

// A unit variant stands for a boolean or number literal as it does for a
// string.
#[wasm_bindgen]
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ModeKind {
    True = true,
    X = "x",
    Y = "y",
}

#[wasm_bindgen]
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DigitsKind {
    Auto = "auto",
    Zero = 0,
    One = 1,
    NegOne = -1,
    Half = 0.5,
}

#[wasm_bindgen]
#[derive(PartialEq, Debug)]
pub enum Width {
    Auto = "auto",
    False = false,
    Px(f64),
}

// A literal variant is told before a payload variant of the literal's type,
// wherever it is declared.
#[wasm_bindgen]
#[derive(PartialEq, Debug)]
pub enum Flag {
    Bool(bool),
    Number(f64),
    True = true,
    Zero = 0,
}

// Only an enum with a boolean or a number may not repeat a literal.
#[wasm_bindgen]
pub enum Repeated {
    A = "a",
    B = "a",
}

#[wasm_bindgen]
pub struct LiteralHolder {
    pub mode: ModeKind,
    pub digits: Option<DigitsKind>,
}

#[wasm_bindgen]
impl LiteralHolder {
    #[wasm_bindgen(constructor)]
    pub fn new(mode: ModeKind, digits: Option<DigitsKind>) -> LiteralHolder {
        LiteralHolder { mode, digits }
    }
}

#[wasm_bindgen]
pub fn mode_kind_roundtrip(m: ModeKind) -> ModeKind {
    m
}

#[wasm_bindgen]
pub fn mode_kind_name(m: ModeKind) -> String {
    match m {
        ModeKind::True => "True",
        ModeKind::X => "X",
        ModeKind::Y => "Y",
        _ => "invalid",
    }
    .into()
}

#[wasm_bindgen]
pub fn optional_digits_roundtrip(d: Option<DigitsKind>) -> Option<DigitsKind> {
    d
}

#[wasm_bindgen]
pub fn digits_vec_roundtrip(d: Vec<DigitsKind>) -> Vec<DigitsKind> {
    d
}

#[wasm_bindgen]
pub fn width_roundtrip(w: Width) -> Width {
    w
}

#[wasm_bindgen]
pub fn optional_width_roundtrip(w: Option<Width>) -> Option<Width> {
    w
}

#[wasm_bindgen]
pub fn flag_roundtrip(f: Flag) -> Flag {
    f
}

#[wasm_bindgen_test]
fn test_literal_enum_exports() {
    js_literal_enums();
}

#[wasm_bindgen_test]
fn test_literal_enum_imports() {
    assert_eq!(js_describe_mode(ModeKind::True), "boolean:true");
    assert_eq!(js_describe_mode(ModeKind::X), "string:x");
    assert_eq!(js_describe_digits(Some(DigitsKind::Auto)), "string:auto");
    assert_eq!(js_describe_digits(Some(DigitsKind::Zero)), "number:0");
    assert_eq!(js_describe_digits(Some(DigitsKind::NegOne)), "number:-1");
    assert_eq!(js_describe_digits(Some(DigitsKind::Half)), "number:0.5");
    assert_eq!(js_describe_digits(None), "undefined:undefined");

    assert_eq!(js_mode_from(&JsValue::TRUE), ModeKind::True);
    assert_eq!(js_mode_from(&JsValue::from("y")), ModeKind::Y);
    for bad in [JsValue::FALSE, JsValue::from("true"), JsValue::from(1)] {
        assert_eq!(js_mode_from(&bad), ModeKind::__Invalid);
    }
    assert_eq!(
        js_optional_digits_from(&JsValue::from(0)),
        Some(DigitsKind::Zero)
    );
    assert_eq!(
        js_optional_digits_from(&JsValue::from(-1)),
        Some(DigitsKind::NegOne)
    );
    assert_eq!(js_optional_digits_from(&JsValue::UNDEFINED), None);
    assert_eq!(js_optional_digits_from(&JsValue::NULL), None);
    assert_eq!(
        js_optional_digits_from(&JsValue::from("0")),
        Some(DigitsKind::__Invalid)
    );
}

#[wasm_bindgen_test]
fn test_literal_enum_js_value() {
    use wasm_bindgen::convert::TryFromJsValue;

    assert_eq!(JsValue::from(ModeKind::True), JsValue::TRUE);
    assert_eq!(JsValue::from(ModeKind::X), JsValue::from("x"));
    assert_eq!(JsValue::from(DigitsKind::NegOne), JsValue::from(-1));
    assert_eq!(JsValue::from(DigitsKind::Half), JsValue::from(0.5));

    assert_eq!(
        ModeKind::from_js_value(&JsValue::TRUE),
        Some(ModeKind::True)
    );
    assert_eq!(ModeKind::from_js_value(&JsValue::FALSE), None);
    assert_eq!(ModeKind::from_js_value(&JsValue::from("true")), None);
    assert_eq!(
        DigitsKind::try_from_js_value_ref(&JsValue::from(0)),
        Some(DigitsKind::Zero)
    );
    assert_eq!(
        DigitsKind::try_from_js_value_ref(&JsValue::from(-0.0)),
        Some(DigitsKind::Zero)
    );
    assert_eq!(
        DigitsKind::try_from_js_value_ref(&JsValue::from("auto")),
        Some(DigitsKind::Auto)
    );
    for bad in [
        JsValue::from("0"),
        JsValue::from(2),
        JsValue::from(f64::NAN),
    ] {
        assert_eq!(DigitsKind::try_from_js_value_ref(&bad), None);
    }
}

#[wasm_bindgen_test]
fn test_literal_dynamic_union() {
    use wasm_bindgen::convert::TryFromJsValue;

    assert_eq!(js_describe_width(Width::False), "boolean:false");
    assert_eq!(js_describe_width(Width::Px(2.5)), "number:2.5");
    assert_eq!(js_width_roundtrip(Width::Auto), Width::Auto);
    assert_eq!(js_width_roundtrip(Width::False), Width::False);
    assert_eq!(js_width_roundtrip(Width::Px(0.0)), Width::Px(0.0));
    assert_eq!(js_optional_width_roundtrip(None), None);
    assert_eq!(
        js_optional_width_roundtrip(Some(Width::False)),
        Some(Width::False)
    );
    assert_eq!(JsValue::from(Width::False), JsValue::FALSE);
    assert!(Width::try_from_js_value(JsValue::TRUE).is_err());

    assert_eq!(js_flag_roundtrip(Flag::True), Flag::True);
    assert_eq!(js_flag_roundtrip(Flag::Bool(true)), Flag::True);
    assert_eq!(js_flag_roundtrip(Flag::Bool(false)), Flag::Bool(false));
    assert_eq!(js_flag_roundtrip(Flag::Zero), Flag::Zero);
    assert_eq!(js_flag_roundtrip(Flag::Number(0.0)), Flag::Zero);
    assert_eq!(js_flag_roundtrip(Flag::Number(1.5)), Flag::Number(1.5));
}
