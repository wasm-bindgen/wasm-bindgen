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

    assert.deepStrictEqual(wasm.tuple_single(['a']), ['a!']);
    assert.deepStrictEqual(wasm.tuple_triple(['a', 1.5, true]), [false, 3, 'a!']);
    assert.deepStrictEqual(
        wasm.tuple_wide([1, -2, 3, 0.5, 1.5, true, 'a', 's']),
        [2, -3, 4, 1, 3, false, 'A', 's!'],
    );

    assert.deepStrictEqual(
        wasm.tuple_deep([[1, 2], ['a', [0.5, 3]]]),
        [[2, 1], ['a!', [1, 4]]],
    );
    assert.deepStrictEqual(
        wasm.tuple_tree([1, [['a', [0.5, 1]], ['b', [1.5, 2]]]]),
        [2, [['b', [1.5, 2]], ['a', [0.5, 1]]]],
    );
    assert.deepStrictEqual(wasm.tuple_tree([0, []]), [1, []]);
    const padding = [[1.5, 2], 3, [4, 5], [[[6, 7.5], 8], [[9, 10.5], 11]]];
    assert.deepStrictEqual(wasm.tuple_padding(padding), padding);

    const handle = { a: 1 };
    const [same, n] = wasm.tuple_handles([handle, 1.5]);
    assert.strictEqual(same, handle);
    assert.strictEqual(n, 1.5);
    assert.deepStrictEqual(wasm.tuple_handles([null, undefined]), [null, undefined]);

    const holder = new wasm.TupleHolder([1.5, -2]);
    assert.deepStrictEqual(holder.point, [1.5, -2]);
    holder.point = [3, 4];
    assert.deepStrictEqual(holder.point, [3, 4]);
    holder.free();
};

exports.js_optional_exports = () => {
    assert.deepStrictEqual(wasm.tuple_optional([7, 'x']), ['x', 7]);
    assert.strictEqual(wasm.tuple_optional(undefined), undefined);
    assert.strictEqual(wasm.tuple_optional(null), undefined);
    assert.strictEqual(wasm.tuple_optional(), undefined);

    assert.deepStrictEqual(
        wasm.tuple_optionals([[1, 'a'], undefined, null, [2, 'b']]),
        [[2, 'b'], undefined, undefined, [1, 'a']],
    );

    assert.deepStrictEqual(wasm.tuple_optional_part([1, ['a', 1.5]]), [2, ['a!', 3]]);
    assert.deepStrictEqual(wasm.tuple_optional_part([1, undefined]), [2, undefined]);
};

exports.js_async_exports = async () => {
    assert.deepStrictEqual(await wasm.tuple_async([7, 'x']), ['x', 7]);
};

exports.js_rejects_wrong_arrays = () => {
    assert.throws(() => wasm.tuple_pair([1]), /wrong type/);
    assert.throws(() => wasm.tuple_pair([1, 'a', 2]), /wrong type/);
    assert.throws(() => wasm.tuple_pair('ab'), /wrong type/);
    assert.throws(() => wasm.tuple_nested([1, [2.5]]), /wrong type/);
    assert.throws(() => wasm.tuple_padded([['a', 1], ['b']]), /wrong type/);
    assert.throws(() => wasm.tuple_padded([['a', 1], [2, 1]]), /wrong type/);
    assert.throws(() => wasm.tuple_single('a'), /wrong type/);
    assert.throws(() => wasm.tuple_triple(['a', 1.5]), /wrong type/);
    assert.throws(() => wasm.tuple_deep([[1, 2], ['a', [0.5]]]), /wrong type/);
    assert.throws(() => wasm.tuple_tree([1, [['a', [0.5, 1]], ['b']]]), /wrong type/);
    assert.throws(() => wasm.tuple_optional([7]), /wrong type/);
    assert.throws(() => wasm.tuple_optionals([[1, 'a'], [2]]), /wrong type/);
    assert.throws(() => wasm.tuple_optional_part([1, ['a']]), /wrong type/);
    // A rejected call leaves the module usable.
    assert.deepStrictEqual(wasm.tuple_pair([1, 'a']), [2, 'a!']);
};

exports.js_swap = ([n, s]) => [s, n];
exports.js_nested = ([a, [f, b]]) => [b, [f + 0.5, a]];
exports.js_scale = v => v.map(([s, f]) => [s + '!', f * 2]);
exports.js_single = ([s]) => [s + '!'];
exports.js_triple = ([s, f, b]) => [!b, f * 2, s + '!'];
exports.js_wide = ([a, b, c, d, e, f, g, h]) =>
    [a + 1, b - 1, c + 1, d * 2, e * 2, !f, g.toUpperCase(), h + '!'];
exports.js_deep = ([[a, b], [s, [f, n]]]) => [[b, a], [s + '!', [f + 0.5, n + 1]]];
exports.js_padding = p => {
    assert.deepStrictEqual(p, [[1.5, 2], 3, [4, 5], [[[6, 7.5], 8], [[9, 10.5], 11]]]);
    return p;
};
exports.js_tree = ([n, v]) => [n + 1, v.slice().reverse()];
exports.js_handles = p => p;
exports.js_optional = p => p === undefined ? undefined : [p[1], p[0]];
exports.js_optionals = v => v.slice().reverse();
exports.js_optional_part = ([n, p]) => [n + 1, p === undefined ? undefined : [p[0] + '!', p[1] * 2]];
exports.js_lent_parts = ([s, n, v]) => s + n + v;
exports.js_fallible = ok => {
    if (!ok) throw new Error('no tuple');
    return [1, 'ok'];
};
exports.js_callback = f => f([7, 'cb']);
exports.js_closure = f => f([1, [2, 3]]);
exports.js_identity = v => v;

const big = 'a'.repeat(200 * 1024);

// Leaked, 100 calls each owning 200 KB would grow memory by 20 MB.
function assertFlat(memory, f) {
    f();
    const before = memory.buffer.byteLength;
    for (let i = 0; i < 100; i++) f();
    assert.ok(memory.buffer.byteLength - before < 4 * 1024 * 1024);
}

exports.js_rejections_leak_nothing = memory => {
    for (const [f, args, message] of [
        [wasm.tuple_leak_enum, [[big, 1.5]], /invalid enum value passed/],
        [wasm.tuple_leak_number, [[big, Symbol()]], /symbol/i],
        [wasm.tuple_leak_nested, [[big, [1, [big, 1.5]]]], /invalid enum value passed/],
        [wasm.tuple_leak_nested, [[big, [1, [big]]]], /wrong type/],
        [wasm.tuple_leak_optional, [[[big, 1], [big]]], /wrong type/],
        [wasm.tuple_leak_optional, [[[big, 1], [big, 1.5]]], /invalid enum value passed/],
        [wasm.tuple_leak_vec, [[[big, 0], [big, 1.5]]], /invalid enum value passed/],
        [wasm.tuple_leak_vec, [[[big, 0], [big]]], /wrong type/],
        [wasm.tuple_leak_second, [[big, 1], [big, 1.5]], /invalid enum value passed/],
        [wasm.tuple_leak_second, [[big, 1], [big]], /wrong type/],
    ]) {
        assertFlat(memory, () => assert.throws(() => f(...args), message));
    }
    // A part that Rust rejects in what an import returned is thrown from the
    // import's caller, once the other parts are dropped.
    assertFlat(memory, () =>
        assert.throws(() => wasm.tuple_leak_returns(0), /invalid enum value passed/));
    assert.strictEqual(wasm.tuple_leak_returns(4), true);
};

exports.js_memory_bytes = memory => memory.buffer.byteLength;
exports.js_leak_throws = () => {
    throw new Error('thrown');
};
exports.js_leak_returns = which => [
    [big, [big, 1.5]],
    [big, [big]],
    [big],
    [big, [Symbol(), 1]],
    ['a', ['b', 1]],
][which];
exports.js_leak_closure = (f, memory) => {
    assertFlat(memory, () => assert.throws(() => f([big, 1.5]), /invalid enum value passed/));
    assertFlat(memory, () => assert.throws(() => f([big]), /wrong type/));
    f(['a', 1]);
};

exports.js_part_kinds = () => {
    assert.deepStrictEqual(
        wasm.tuple_wide_numbers([-5n, 2n ** 100n, true, '🌍']),
        [5n, 2n ** 100n + 1n, false, '🌍'],
    );
    assert.deepStrictEqual(
        wasm.tuple_bytes([new Uint8Array([1, 2, 3]), new Float64Array([1.5])]),
        [new Uint8Array([3, 2, 1]), new Float64Array([1.5])],
    );
    const [point, points] = wasm.tuple_structs([
        new wasm.TuplePoint(1),
        [[new wasm.TuplePoint(2), 3], [new wasm.TuplePoint(4), 5]],
    ]);
    assert.ok(point instanceof wasm.TuplePoint);
    assert.strictEqual(point.x, 2);
    assert.deepStrictEqual(points.map(([p, n]) => [p.x, n]), [[4, 5], [2, 3]]);
    assert.throws(() => wasm.tuple_structs([{}, []]), /wrong type|expected instance/);

    assert.deepStrictEqual(
        wasm.tuple_enums([wasm.TupleEnum.B, undefined, 'blue']),
        [wasm.TupleEnum.B, undefined, 'blue'],
    );
    assert.deepStrictEqual(wasm.tuple_static_parts(), ['static', 1]);
};
exports.js_wide_numbers = ([a, b, c, d]) => [-a, b + 1n, !c, d];
exports.js_bytes = ([a, b]) => {
    assert.ok(a instanceof Uint8Array && b instanceof Float64Array);
    return [a.slice().reverse(), b];
};
exports.js_structs = ([p, v]) => {
    assert.ok(p instanceof wasm.TuplePoint);
    return [new wasm.TuplePoint(p.x + 1), v];
};
exports.js_enums = p => p;
exports.js_lent_slices = ([bytes, strings, n]) => {
    assert.ok(bytes instanceof Uint8Array);
    assert.deepStrictEqual(strings, ['a', 'bc']);
    return bytes.reduce((a, b) => a + b, 0) + strings.join('').length + n;
};
exports.js_lent_elements = v => v.map(([s, n]) => s + n).join('');
exports.js_lent_closure = ([f, n]) => f(n);

const show = v => JSON.stringify(v) ?? 'undefined';
exports.js_borrowed = show;
exports.js_borrowed_nested = show;
exports.js_borrowed_slice = show;
exports.js_borrowed_optional = show;
exports.js_show = show;
exports.js_apply = (x, f) => f(x);

class Thing {}
exports.js_thing = () => new Thing();
exports.js_more_kinds = p => {
    assert.ok(p[0] instanceof Thing);
    assert.deepStrictEqual(p.slice(1), [[[[1, 'a']], []], null, [[1, 2]], [[1, 'p'], ['red', 2]]]);
    return p;
};
exports.js_more_parts = () => {
    const thing = new Thing();
    const given = [thing, [[[1, 'a']], []], 'n', undefined, ['red', [[2, 'q'], 3]]];
    const back = wasm.tuple_more_kinds(given);
    assert.strictEqual(back[0], thing);
    assert.deepStrictEqual(back.slice(1), given.slice(1));
};
exports.js_owned_closure = ([f, n]) => f(n);

// An array whose parts are getters, each handing out the value it was given
// on its first read and `forged` from then on.
function getters(parts, forged, reads) {
    const array = new Array(parts.length);
    parts.forEach((part, i) => {
        let read = false;
        Object.defineProperty(array, i, {
            get() {
                reads[i] = (reads[i] ?? 0) + 1;
                if (read) return forged(part);
                read = true;
                return part;
            },
        });
    });
    return array;
}

exports.js_reads_parts_once = () => {
    // A part is checked and then taken, so one that is read again for the
    // taking could be another value than the one that was checked.
    const forged = part => {
        if (part instanceof wasm.TuplePoint) return { __destroy_into_raw: () => 8, __wbg_ptr: 8 };
        if (typeof part === 'string') return 5;
        return part;
    };
    const reads = [];
    const inner = [];
    const tuple = getters(
        [new wasm.TuplePoint(1), 'a', getters([new wasm.TuplePoint(2), 'b'], forged, inner)],
        forged,
        reads,
    );
    assert.strictEqual(wasm.tuple_point_string(tuple), '1a2b');
    assert.deepStrictEqual(reads, [1, 1, 1]);
    assert.deepStrictEqual(inner, [1, 1]);

    const element = [];
    const elements = [getters([new wasm.TuplePoint(3), 'cd'], forged, element)];
    assert.strictEqual(wasm.tuple_point_strings(elements), 5);
    assert.deepStrictEqual(element, [1, 1]);
};
