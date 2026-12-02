const wasm = require('wasm-bindgen-test.js');
const assert = require('assert');

exports.js_option_ref_struct = () => {
    const s = new wasm.OptionRefStruct(42);
    assert.strictEqual(wasm.option_ref_value(s), 42);
    assert.strictEqual(wasm.option_ref_value(undefined), undefined);
    assert.strictEqual(wasm.option_ref_value(null), undefined);
    assert.strictEqual(wasm.option_ref_value(), undefined);

    // Borrowed, not consumed: the instance is still usable afterwards.
    assert.strictEqual(s.value(), 42);
    assert.strictEqual(s.sum(s), 84);
    assert.strictEqual(s.sum(undefined), 42);

    // `Nullable` claims `null`, and leaves `undefined` to the instance check.
    assert.strictEqual(wasm.nullable_ref_value(s), 42);
    assert.strictEqual(wasm.nullable_ref_value(null), null);
    assert.throws(() => wasm.nullable_ref_value(undefined));
    assert.strictEqual(wasm.nullable_option_ref_value(s), '42');
    assert.strictEqual(wasm.nullable_option_ref_value(null), 'null');
    assert.strictEqual(wasm.nullable_option_ref_value(undefined), 'none');
    assert.strictEqual(s.value(), 42);

    // The borrow lasts for the call: a mutable borrow during it is
    // rejected, and one after it succeeds.
    const result = wasm.option_ref_during_call(s, () => {
        assert.strictEqual(s.value(), 42);
        assert.throws(() => s.set_value(1), /recursive use of an object/);
    });
    assert.strictEqual(result, 42);
    s.set_value(7);
    assert.strictEqual(wasm.option_ref_value(s), 7);

    assert.throws(() => wasm.option_ref_and_mut(s, s), /recursive use of an object/);
    assert.throws(() => wasm.option_ref_value({}), /expected instance of OptionRefStruct/);

    // An instance moved into an earlier argument, or freed, is not `None`.
    const t = new wasm.OptionRefStruct(1);
    assert.throws(() => wasm.option_ref_and_owned(t, t), /null pointer passed to rust|moved value/);
    s.free();
    assert.throws(() => wasm.option_ref_value(s), /null pointer passed to rust|moved value/);
    assert.throws(() => wasm.nullable_ref_value(s), /null pointer passed to rust|moved value/);
    assert.throws(() => wasm.nullable_option_ref_value(s), /null pointer passed to rust|moved value/);
};

exports.js_option_ref_struct_async = async () => {
    const s = new wasm.OptionRefStruct(3);
    assert.strictEqual(await wasm.option_ref_value_async(s), 3);
    assert.strictEqual(await wasm.option_ref_value_async(undefined), undefined);
    assert.strictEqual(await wasm.nullable_option_ref_value_async(s), '3');
    assert.strictEqual(await wasm.nullable_option_ref_value_async(null), 'null');
    assert.strictEqual(await wasm.nullable_option_ref_value_async(undefined), 'none');
    assert.strictEqual(s.value(), 3);
    s.free();
    // Debug glue throws before the call rather than rejecting.
    await assert.rejects(async () => wasm.option_ref_value_async(s), /null pointer passed to rust|moved value/);
    await assert.rejects(async () => wasm.nullable_option_ref_value_async(s), /null pointer passed to rust|moved value/);
};
