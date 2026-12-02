const wasm = require('wasm-bindgen-test.js');
const assert = require('assert');

exports.js_exports = () => {
    assert.deepStrictEqual(wasm.tuple_pair([1, 'ü🌍']), [2, 'ü🌍!']);
    assert.deepStrictEqual(wasm.tuple_pair([4294967294, '']), [4294967295, '!']);

    assert.deepStrictEqual(
        wasm.tuple_padded([['a', 1.5], ['', -0.5], ['ü🌍', 1e300]]),
        [['A', 3], ['', -1], ['Ü🌍', 2e300]],
    );
    assert.deepStrictEqual(wasm.tuple_padded([]), []);

    assert.deepStrictEqual(wasm.tuple_nested([1, [2.5, 4294967295]]), [4294967295, [3, 1]]);

    assert.deepStrictEqual(wasm.tuple_fallible(true), [1, 4294967295]);
    assert.throws(() => wasm.tuple_fallible(false), /no pair/);
};

exports.js_rejects_wrong_arrays = () => {
    assert.throws(() => wasm.tuple_pair([1]), /wrong type/);
    assert.throws(() => wasm.tuple_pair([1, 'a', 2]), /wrong type/);
    assert.throws(() => wasm.tuple_pair('ab'), /wrong type/);
    assert.throws(() => wasm.tuple_nested([1, [2.5]]), /wrong type/);
    assert.throws(() => wasm.tuple_padded([['a', 1], ['b']]), /wrong type/);
    assert.throws(() => wasm.tuple_padded([['a', 1], [2, 1]]), /wrong type/);
    // A rejected call leaves the module usable.
    assert.deepStrictEqual(wasm.tuple_pair([1, 'a']), [2, 'a!']);
};

exports.js_swap = ([n, s]) => [s, n];
exports.js_nested = ([a, [f, b]]) => [b, [f + 0.5, a]];
exports.js_scale = v => v.map(([s, f]) => [s + '!', f * 2]);
