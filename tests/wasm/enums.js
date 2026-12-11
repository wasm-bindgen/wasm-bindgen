const wasm = require('wasm-bindgen-test.js');
const assert = require('assert');

exports.js_c_style_enum = () => {
    assert.strictEqual(wasm.Color.Green, 0);
    assert.strictEqual(wasm.Color.Yellow, 1);
    assert.strictEqual(wasm.Color.Red, 2);
    assert.strictEqual(wasm.Color[0], 'Green');
    assert.strictEqual(wasm.Color[1], 'Yellow');
    assert.strictEqual(wasm.Color[2], 'Red');
    assert.strictEqual(Object.keys(wasm.Color).length, 6);

    assert.strictEqual(wasm.enum_cycle(wasm.Color.Green), wasm.Color.Yellow);
};

exports.js_c_style_enum_with_custom_values = () => {
    assert.strictEqual(wasm.ColorWithCustomValues.Green, 21);
    assert.strictEqual(wasm.ColorWithCustomValues.Yellow, 34);
    assert.strictEqual(wasm.ColorWithCustomValues.Red, 2);
    assert.strictEqual(wasm.ColorWithCustomValues[21], 'Green');
    assert.strictEqual(wasm.ColorWithCustomValues[34], 'Yellow');
    assert.strictEqual(wasm.ColorWithCustomValues[2], 'Red');
    assert.strictEqual(Object.keys(wasm.ColorWithCustomValues).length, 6);

    assert.strictEqual(wasm.enum_with_custom_values_cycle(wasm.ColorWithCustomValues.Green), wasm.ColorWithCustomValues.Yellow);
};

exports.js_handle_optional_enums = x => wasm.handle_optional_enums(x);

exports.js_expect_enum = (a, b) => {
  assert.strictEqual(a, b);
};

exports.js_expect_enum_none = a => {
  assert.strictEqual(a, undefined);
};

exports.js_renamed_enum = b => {
  assert.strictEqual(wasm.JsRenamedEnum.B, b);
};

exports.js_enum_with_error_variant = () => {
    assert.strictEqual(wasm.EnumWithErrorVariant.Error, 2);
};

exports.js_numeric_enum_abi = () => {
    assert.strictEqual(wasm.signed_enum_flip(wasm.SignedEnum.Max), -2147483648);
    assert.strictEqual(wasm.signed_enum_flip(-2147483648), wasm.SignedEnum.Max);
    assert.strictEqual(wasm.unsigned_top_enum(), 4294967295);
    for (const bad of [NaN, 1.5, 2 ** 32]) {
        assert.throws(() => wasm.enum_cycle(bad), /invalid enum value passed/);
        assert.throws(() => wasm.handle_optional_enums(bad), /invalid enum value passed/);
    }
    assert.strictEqual(wasm.handle_optional_enums(undefined), undefined);
};

exports.js_echo_signed_enum = e => {
    assert.strictEqual(e, -2147483648);
    return e;
};

exports.js_echo_unsigned_top_enum = e => {
    assert.strictEqual(e, 4294967295);
    return e;
};

// Helper to create a Foo object for testing
exports.makeFoo = () => {
    return { type: 'Foo', data: 'test' };
};

// Round-trip helpers that force the wasm/JS boundary so the dynamic-union
// dispatcher actually runs. Each just calls back into the corresponding
// exported Rust function with the value unchanged.
exports.js_string_enum_fallback_roundtrip = e => wasm.string_enum_fallback_roundtrip(e);
exports.js_nested_union_roundtrip = o => wasm.nested_union_roundtrip(o);
exports.js_optional_union_roundtrip = o => wasm.optional_union_roundtrip(o);
exports.js_fallback_union_roundtrip = u => wasm.fallback_union_roundtrip(u);
exports.js_shade_union_roundtrip = u => wasm.shade_union_roundtrip(u);
exports.js_union_vec_roundtrip = v => {
    assert.ok(Array.isArray(v));
    return wasm.union_vec_roundtrip(v);
};
exports.js_union_list = () => ['green', 'custom', 7];
exports.js_outer_union_vec_len = withBadElement =>
    wasm.outer_union_vec_len(withBadElement ? ['loading', true, 'foo', {}] : ['loading', 'foo', 3]);

exports.js_show = v => JSON.stringify(v) ?? 'undefined';
let kept;
exports.js_keep = v => {
    kept = v;
};
exports.js_kept = () => JSON.stringify(kept);

// Async round-trip: returning from an `async function` produces a
// `Promise<Union>` on the JS side; awaiting it on the Rust import side
// requires `From<Promise<Union>> for JsFuture<Union>` to compile.
exports.js_async_union_roundtrip = async o => wasm.async_union_roundtrip(o);

// Same shape, `Result<Union, JsValue>` form (success-only here; reject
// path is exercised by other catch tests in the suite).
exports.js_async_union_result = async o => wasm.async_union_roundtrip(o);

exports.js_describe_literal = v => `${typeof v}:${v}`;
exports.js_identity = v => v;
exports.js_width_roundtrip = w => wasm.width_roundtrip(w);
exports.js_optional_width_roundtrip = w => wasm.optional_width_roundtrip(w);
exports.js_flag_roundtrip = f => wasm.flag_roundtrip(f);

exports.js_literal_enums = () => {
    for (const mode of [true, 'x', 'y']) {
        assert.strictEqual(wasm.mode_kind_roundtrip(mode), mode);
    }
    assert.strictEqual(wasm.mode_kind_name(true), 'True');
    for (const bad of [false, 'true', 1, 'z', undefined]) {
        assert.strictEqual(wasm.mode_kind_name(bad), 'invalid');
    }

    for (const digits of ['auto', 0, 1, -1, 0.5]) {
        assert.strictEqual(wasm.optional_digits_roundtrip(digits), digits);
    }
    assert.strictEqual(wasm.optional_digits_roundtrip(undefined), undefined);
    assert.strictEqual(wasm.optional_digits_roundtrip(null), undefined);
    assert.deepStrictEqual(wasm.digits_vec_roundtrip(['auto', 0, -1, 0.5]), ['auto', 0, -1, 0.5]);

    const holder = new wasm.LiteralHolder(true, 0);
    assert.strictEqual(holder.mode, true);
    assert.strictEqual(holder.digits, 0);
    holder.mode = 'y';
    holder.digits = undefined;
    assert.strictEqual(holder.mode, 'y');
    assert.strictEqual(holder.digits, undefined);
    holder.free();

    for (const width of ['auto', false, 0, 2.5]) {
        assert.strictEqual(wasm.width_roundtrip(width), width);
        assert.strictEqual(wasm.optional_width_roundtrip(width), width);
    }
    assert.strictEqual(wasm.optional_width_roundtrip(undefined), undefined);
    assert.throws(() => wasm.width_roundtrip(true), /invalid dynamic union value/);

    for (const flag of [true, false, 0, 2]) {
        assert.strictEqual(wasm.flag_roundtrip(flag), flag);
    }
};
