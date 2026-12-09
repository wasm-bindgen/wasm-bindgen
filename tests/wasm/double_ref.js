const assert = require('assert');

exports.check_double_ref_u32 = (val, optSome, optNone, nullSome, nullVal) => {
    assert.strictEqual(val, 42);
    assert.strictEqual(optSome, 42);
    assert.strictEqual(optNone, undefined);
    assert.strictEqual(nullSome, 42);
    assert.strictEqual(nullVal, null);
};

exports.check_double_ref_safe_int = (val, optSome, optNone, nullSome, nullVal) => {
    assert.strictEqual(val, 9007199254740991);
    assert.strictEqual(optSome, 9007199254740991);
    assert.strictEqual(optNone, undefined);
    assert.strictEqual(nullSome, 9007199254740991);
    assert.strictEqual(nullVal, null);
};

exports.check_double_ref_str = (s, optS, nullS, owned, optOwned) => {
    assert.strictEqual(s, 'hello');
    assert.strictEqual(optS, 'hello');
    assert.strictEqual(nullS, null);
    assert.strictEqual(owned, 'world');
    assert.strictEqual(optOwned, 'world');
};

exports.check_double_ref_jsvalue = (v, optV, nullV) => {
    assert.strictEqual(v, 'jsv');
    assert.strictEqual(optV, 'jsv');
    assert.strictEqual(nullV, null);
};

exports.check_ref_jserror = (e1, e2) => {
    assert.ok(e1 instanceof Error);
    assert.strictEqual(e1.message, 'boom');
    assert.ok(e2 instanceof Error);
    assert.strictEqual(e2.message, 'boom');
};

exports.check_ref_num_enum = (a, b, optA, optNone, nullA, nullVal, optB, nullB) => {
    assert.strictEqual(a, 1);
    assert.strictEqual(b, 2);
    assert.strictEqual(optA, 1);
    assert.strictEqual(optNone, undefined);
    assert.strictEqual(nullA, 2);
    assert.strictEqual(nullVal, null);
    assert.strictEqual(optB, 2);
    assert.strictEqual(nullB, null);
};

exports.check_ref_str_enum = (a, b, optA, optNone, nullA, nullVal, optB, nullB) => {
    assert.strictEqual(a, 'alpha');
    assert.strictEqual(b, 'beta');
    assert.strictEqual(optA, 'alpha');
    assert.strictEqual(optNone, undefined);
    assert.strictEqual(nullA, 'beta');
    assert.strictEqual(nullVal, null);
    assert.strictEqual(optB, 'beta');
    assert.strictEqual(nullB, null);
};

exports.check_double_ref_slice = (memory, bytes, optBytes, optNone, nullBytes, nullVal, asArray) => {
    assert.ok(bytes instanceof Uint8Array);
    assert.notStrictEqual(bytes.buffer, memory.buffer);
    assert.deepStrictEqual(Array.from(bytes), [1, 2, 3]);

    assert.ok(optBytes instanceof Uint8Array);
    assert.notStrictEqual(optBytes.buffer, memory.buffer);
    assert.deepStrictEqual(Array.from(optBytes), [1, 2, 3]);
    assert.strictEqual(optNone, undefined);

    assert.ok(nullBytes instanceof Uint8Array);
    assert.notStrictEqual(nullBytes.buffer, memory.buffer);
    assert.deepStrictEqual(Array.from(nullBytes), [1, 2, 3]);
    assert.strictEqual(nullVal, null);

    assert.ok(Array.isArray(asArray));
    assert.deepStrictEqual(asArray, [1, 2, 3]);
};

exports.check_generic_ref_vec_array = (x) => {
    assert.ok(Array.isArray(x));
    assert.deepStrictEqual(x, [1, 2, 3]);
};
