const wasm = require('wasm-bindgen-test.js');
const assert = require('assert');

const big = 'a'.repeat(200 * 1024);
const MAX_GROWTH = 4 * 1024 * 1024;

function assertFlat(memory, f) {
    f();
    const before = memory.buffer.byteLength;
    for (let i = 0; i < 100; i++) f();
    assert.ok(memory.buffer.byteLength - before < MAX_GROWTH);
}

const live = () => wasm.Kept.liveCount();
const wrongType = /array contains a value of the wrong type/;

exports.rejectedByRust = () => {
    const before = live();
    // Only Rust knows an instance it has borrowed, and it's then handed
    // every element, dropping them all.
    for (const rejected of [
        (a, c) => wasm.rejected_points([a, c]),
        (a, c) => wasm.rejected_maybe_points([a, undefined, c]),
        (a, c) => wasm.rejected_nested_points([[a], [c]]),
    ]) {
        const a = new wasm.Kept(1);
        const c = new wasm.Kept(3);
        assert.throws(
            () => a.whileBorrowed(() => rejected(a, c)),
            /while it was borrowed/,
        );
        assert.strictEqual(a.__wbg_ptr, 0);
        assert.strictEqual(c.__wbg_ptr, 0);
        assert.strictEqual(live(), before);
    }
};

// A debug build's glue knows an instance that an argument ahead of it has
// taken, where it comes to take it again.
exports.rejectedMoved = () => {
    const before = live();
    const moved = /Attempt to use a moved value/;
    let a = new wasm.Kept(1);
    let b = new wasm.Kept(2);
    assert.strictEqual(a.eat(b, new wasm.Kept(3)), 3);
    a = new wasm.Kept(1);
    b = new wasm.Kept(2);
    if (process.env.WASM_BINDGEN_NO_DEBUG != null) {
        // Rust is otherwise given it as no instance.
        assert.strictEqual(a.eat(b, b), 2);
        assert.strictEqual(live(), before);
        return;
    }
    assert.throws(() => a.eat(b, b), moved);
    assert.strictEqual(a.__wbg_ptr, 0);
    assert.strictEqual(b.__wbg_ptr, 0);
    assert.strictEqual(live(), before);

    a = new wasm.Kept(1);
    assert.throws(() => a.eat(a, null), moved);
    assert.strictEqual(live(), before);
    a = new wasm.Kept(1);
    assert.throws(() => a.mergeMaybe(a), moved);
    assert.strictEqual(live(), before);
    a = new wasm.Kept(1);
    assert.throws(() => wasm.rejected_point_then_point(a, a), moved);
    assert.throws(() => wasm.rejected_point_then_maybe_point(a, a), moved);
    assert.strictEqual(live(), before);
    a = new wasm.Kept(1);
    assert.throws(() => wasm.rejected_points_then_point([a], a), moved);
    assert.strictEqual(live(), before);
};

// A debug build's glue rejects what isn't an array, where a string would
// otherwise be taken as its characters and a number as no values.
exports.rejectedNotArrays = () => {
    if (process.env.WASM_BINDGEN_NO_DEBUG != null) return;
    const notArray = /expected an array, found/;
    for (const v of ['ab', 5, {}, true]) {
        assert.throws(() => wasm.rejected_names(v), notArray);
        assert.throws(() => wasm.rejected_boxed_names(v), notArray);
        assert.throws(() => wasm.rejected_maybe_names(v), notArray);
        assert.throws(() => wasm.rejected_points(v), notArray);
    }
    assert.throws(() => wasm.rejected_names(null), notArray);
    assert.strictEqual(wasm.rejected_maybe_names(undefined), 0);
    assert.strictEqual(wasm.rejected_maybe_names(null), 0);
    assert.strictEqual(wasm.rejected_maybe_names(['a']), 1);
    assert.strictEqual(wasm.rejected_returned_names(), true);
};

// A sequence of `char`, `bool` or an enum has never asserted an array: it
// takes whatever has a `length` as its elements, and anything else as none.
exports.takenNotArrays = () => {
    assert.deepStrictEqual(wasm.rejected_chars('ab'), ['a', 'b']);
    assert.deepStrictEqual(wasm.rejected_maybe_chars('ab'), ['a', 'b']);
    assert.deepStrictEqual(wasm.rejected_chars({ length: 2, 0: 'a', 1: 'b' }), ['a', 'b']);
    assert.deepStrictEqual(wasm.rejected_chars(new Set(['a'])), []);
    assert.deepStrictEqual(wasm.rejected_bools({ length: 2, 0: true, 1: false }), [true, false]);
    assert.deepStrictEqual(wasm.rejected_bools(new Set([true])), []);
    assert.deepStrictEqual(wasm.rejected_levels({ length: 2, 0: 1, 1: 2 }), [1, 2]);
    assert.deepStrictEqual(wasm.rejected_levels(new Set([1])), []);
    assert.deepStrictEqual(wasm.rejected_level_names('ab'), ['a', 'b']);
    assert.deepStrictEqual(wasm.rejected_level_names(new Set(['a'])), []);
};

// A sequence whose cells come to more bytes than can be allocated is
// rejected, where the size would otherwise wrap to one that can.
exports.rejectedSizes = () => {
    const tooBig = /invalid malloc request/;
    const before = live();
    for (const length of [2 ** 28, 2 ** 29, 2 ** 32 - 1]) {
        const huge = new Array(length);
        assert.throws(() => wasm.rejected_maybe_strings(huge), tooBig);
        assert.throws(() => wasm.rejected_maybe_maybe_strings(huge), tooBig);
        assert.throws(() => wasm.rejected_nested_maybe_strings([['a'], huge]), tooBig);
        assert.throws(() => wasm.rejected_named(new wasm.Kept(1), huge), tooBig);
    }
    assert.strictEqual(live(), before);
    assert.strictEqual(wasm.rejected_maybe_strings(['a', undefined]), 2);
    assert.strictEqual(wasm.rejected_maybe_maybe_strings(['a', undefined]), 2);
    assert.strictEqual(wasm.rejected_nested_maybe_strings([['a'], [undefined]]), 2);
};

// A sequence of `()` is only a length, bounded by the most an `Array` holds,
// with nothing allocated for it. A rejected one leaks nothing beside the
// call's other arguments.
exports.rejectedUnits = (memory) => {
    const tooBig = /invalid malloc request/;
    const before = live();
    const a = new wasm.Kept(1);

    assert.strictEqual(wasm.rejected_units([undefined, undefined]), 2);
    assert.strictEqual(wasm.rejected_units({ length: 2 }), 2);
    // A length that isn't a whole number takes the values below it, and one
    // that isn't a number is no values.
    assert.strictEqual(wasm.rejected_units({ length: 1.5 }), 1);
    for (const length of [NaN, -0.5]) {
        assert.strictEqual(wasm.rejected_units({ length }), 0);
    }
    assert.strictEqual(wasm.rejected_maybe_units(undefined), -1);
    assert.strictEqual(wasm.rejected_maybe_units(null), -1);
    assert.strictEqual(wasm.rejected_maybe_units([]), 0);

    // A length below none, or above the most an `Array` has, is rejected.
    for (const length of [-(2 ** 31), -1, 2 ** 32, 2 ** 53, Infinity]) {
        assert.throws(() => wasm.rejected_units({ length }), tooBig);
        assert.throws(() => wasm.rejected_maybe_units({ length }), tooBig);
        // Ahead of the instance and the names, which are left with JS.
        assertFlat(memory, () => assert.throws(
            () => wasm.rejected_units_then_point_names({ length }, a, [big]),
            tooBig,
        ));
        assert.strictEqual(a.value, 1);
        // After them, which are released.
        assertFlat(memory, () => assert.throws(
            () => wasm.rejected_point_names_then_units(new wasm.Kept(2), [big, big], { length }),
            tooBig,
        ));
        assert.strictEqual(live(), before + 1);
    }

    // Anything but `undefined` is rejected, in every build.
    for (const bad of [[undefined, null], [1], [''], [[]]]) {
        assert.throws(() => wasm.rejected_units(bad), wrongType);
        assert.throws(() => wasm.rejected_maybe_units(bad), wrongType);
        assertFlat(memory, () => assert.throws(
            () => wasm.rejected_point_names_then_units(new wasm.Kept(2), [big, big], bad),
            wrongType,
        ));
        assert.strictEqual(live(), before + 1);
    }

    a.free();
    assert.strictEqual(live(), before);
};

function seeded(a) {
    return () => {
        a = (a + 0x6D2B79F5) | 0;
        let t = Math.imul(a ^ (a >>> 15), 1 | a);
        t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
        return ((t ^ (t >>> 14)) >>> 0) / 2 ** 32;
    };
}

// Each call's sequences answer through a `Proxy`, and on one read of one of
// them something of the call changes: an element, a length, an instance's
// pointer or its class. However far the call then got, every instance is
// either still with JS or freed, and nothing else is left allocated.
exports.rejectedChanging = (memory) => {
    const calls = [
        ['rejected_names', () => [[big, 'b', 'c']]],
        ['rejected_boxed_names', () => [[big, 'b']]],
        ['rejected_maybe_names', () => [[big, 'b']]],
        ['rejected_maybe_strings', () => [[big, undefined, 'c']]],
        ['rejected_maybe_maybe_strings', () => [[big, undefined]]],
        ['rejected_nested_maybe_strings', () => [[[big], [undefined, 'c']]]],
        ['rejected_maybe_nested', () => [[[big], undefined, ['c']]]],
        ['rejected_points', k => [[k(), k(), k()]]],
        ['rejected_maybe_points', k => [[k(), undefined, k()]]],
        ['rejected_nested_points', k => [[[k()], [k(), k()]]]],
        ['rejected_chars', () => [['a', 'b']]],
        ['rejected_maybe_chars', () => [['a', 'b']]],
        ['rejected_bools', () => [[true, false]]],
        ['rejected_levels', () => [[1, 2]]],
        ['rejected_level_names', () => [['a', 'b']]],
        ['rejected_names_then_maybe_numbers', () => [[big], [1n, undefined]]],
        ['rejected_names_then_point', (k, flat) => [[big, 'b'], flat()]],
        ['rejected_nested_names_then_point', (k, flat) => [[[big], ['b']], flat()]],
        ['rejected_points_then_point', (k, flat) => [[k(), k()], flat()]],
        ['rejected_point_then_names', (k, flat) => [flat(), [big, 'b']]],
        ['rejected_point_then_nested', (k, flat) => [flat(), [[big], ['b']]]],
        ['rejected_points_then_chars', (k, flat) => [[k()], flat(), ['a', 'b']]],
        ['rejected_points_then_maybe_chars', k => [[k(), k()], [undefined, 'a']]],
        ['rejected_named', (k, flat) => [flat(), [big]]],
    ];
    const random = seeded(1);
    const pick = values => values[Math.floor(random() * values.length)];
    const before = live();
    let settled;
    for (let i = 0; i < 3000; i++) {
        if (i === 300) settled = memory.buffer.byteLength;
        // The instances of sequences, and every instance of the call.
        const stored = [];
        const all = [];
        const instance = () => {
            const k = new wasm.Kept(all.length);
            all.push(k);
            return k;
        };
        const sequences = [];
        const wrap = value => {
            if (!Array.isArray(value)) return value;
            const sequence = { target: value.map(wrap), reads: new Map(), answers: new Map() };
            sequences.push(sequence);
            return new Proxy(sequence.target, {
                get(target, key) {
                    if (typeof key !== 'string') return target[key];
                    const nth = (sequence.reads.get(key) || 0) + 1;
                    sequence.reads.set(key, nth);
                    if (sequence === change.on && key === change.key && nth === change.nth) {
                        change.make();
                    }
                    if (sequence.answers.has(key)) return sequence.answers.get(key);
                    // A length that never ends is only read so far.
                    if (Number(key) >= target.length + 8) throw new Error('read past the values');
                    return target[key];
                },
            });
        };
        const [name, make] = pick(calls);
        const args = make(
            () => {
                const k = instance();
                stored.push(k);
                return k;
            },
            instance,
        ).map(wrap);

        const on = pick(sequences);
        const of = pick(sequences);
        const length = of.target.length;
        const index = String(Math.floor(random() * (length + 1)));
        const changes = {
            element: () => of.answers.set(index, pick([
                42, 'x', 1n, true, undefined, null, {}, ['x'], Symbol(), big,
                { __wbg_ptr: 1 }, Object.create(wasm.Kept.prototype),
                stored.length ? pick(stored) : instance(),
            ])),
            length: () => of.answers.set('length', pick([
                0, length - 1, length + 1, length + 3, length + 0.5, 1.5, -1,
                2 ** 31, 2 ** 32 - 1,
            ])),
            shorter: () => { of.target.length = Math.floor(random() * length); },
            pointer: () => {
                const k = stored.length ? pick(stored) : instance();
                if (k.__wbg_ptr) wasm.Kept.prototype.free.call(k);
            },
            class: () => Object.setPrototypeOf(pick(all.length ? all : [instance()]), Object.prototype),
        };
        const kind = pick(Object.keys(changes));
        const change = {
            on,
            key: random() < 0.3 ? 'length' : String(Math.floor(random() * on.target.length)),
            nth: 1 + Math.floor(random() * 3),
            make: changes[kind],
        };
        const what = `${i}: ${name}, ${kind} on read ${change.nth} of ${change.key}`;

        try {
            wasm[name](...args);
        } catch (e) {
            // Neither a trap nor a write outside the memory.
            assert.ok(!(e instanceof WebAssembly.RuntimeError || e instanceof RangeError), `${what}: ${e}`);
        }
        const held = all.filter(k => k.__wbg_ptr !== 0);
        assert.strictEqual(live(), before + held.length, what);
        for (const k of held) {
            Object.setPrototypeOf(k, wasm.Kept.prototype);
            assert.strictEqual(typeof k.value, 'number', what);
            k.free();
        }
        assert.strictEqual(live(), before, what);
    }
    assert.ok(memory.buffer.byteLength - settled < MAX_GROWTH);
};

exports.jsNotNames = () => 'notarray';

exports.jsTakesMixed = (points) => points.forEach(point => point.free());

exports.jsTakesOwned = (a, b) => {
    a.free();
    b.free();
};

exports.jsBadNames = () => ['a', 5];

exports.jsBadPoints = () => [new wasm.Kept(1), new wasm.Kept(2), {}];

exports.jsBadNestedPoints = () => [[new wasm.Kept(1)], [new wasm.Kept(2), 1]];

// Runs `f` with `object[name]` throwing on its `nth` call.
function failing(object, name, nth, f) {
    const original = object[name];
    let calls = 0;
    object[name] = function (...args) {
        if (++calls === nth) throw new Error('failed decode');
        return original.apply(this, args);
    };
    try {
        return f(() => { calls = 0; });
    } finally {
        object[name] = original;
    }
}

exports.failedDecodes = (memory) => {
    // A string that fails to decode releases the rest, and their buffer.
    failing(TextDecoder.prototype, 'decode', 2, reset => {
        assertFlat(memory, () => {
            reset();
            assert.throws(() => wasm.given_names(3), /failed decode/);
        });
    });
    failing(TextDecoder.prototype, 'decode', 4, reset => {
        assertFlat(memory, () => {
            reset();
            assert.throws(() => wasm.given_nested_names(3), /failed decode/);
        });
    });

    // A point that fails to wrap frees the ones not yet wrapped, and leaves
    // the wrapped ones to their wrappers.
    for (const given of [wasm.given_points, wasm.given_maybe_points]) {
        const before = live();
        const wrapped = [];
        const wrap = wasm.Kept.__wrap;
        failing(wasm.Kept, '__wrap', 3, () => {
            const failingWrap = wasm.Kept.__wrap;
            wasm.Kept.__wrap = function (ptr) {
                const point = failingWrap.call(this, ptr);
                wrapped.push(point);
                return point;
            };
            assert.throws(() => given(5), /failed decode/);
        });
        assert.strictEqual(wasm.Kept.__wrap, wrap);
        assert.deepStrictEqual(wrapped.map(point => point.value), [0, 1]);
        assert.strictEqual(live(), before + 2);
        wrapped.forEach(point => point.free());
        assert.strictEqual(live(), before);
    }

    // An argument that fails to decode releases the ones after it too.
    assert.strictEqual(wasm.given_mixed(), false);
    failing(wasm.Kept, '__wrap', 1, reset => {
        const before = live();
        const handles = wasm.rejected_handles();
        assertFlat(memory, () => {
            reset();
            assert.strictEqual(wasm.given_mixed(), true);
        });
        assert.strictEqual(live(), before);
        assert.strictEqual(wasm.rejected_handles(), handles);
    });

    // So are the flat arguments beside a sequence that fails to decode,
    // which nothing has wrapped or taken by then.
    failing(TextDecoder.prototype, 'decode', 1, reset => {
        const before = live();
        const handles = wasm.rejected_handles();
        assertFlat(memory, () => {
            reset();
            assert.strictEqual(wasm.given_owned(), true);
        });
        assert.strictEqual(live(), before);
        assert.strictEqual(wasm.rejected_handles(), handles);
    });

    // A handle that fails to load drops the rest. Without reference types
    // a handle is read off the JS heap, which can't fail.
    for (const given of [wasm.given_values, wasm.given_maybe_values]) {
        assert.deepStrictEqual(given(3), ['v0', 'v1', 'v2']);
        const before = wasm.rejected_handles();
        let failed = true;
        failing(WebAssembly.Table.prototype, 'get', 2, () => {
            try {
                given(3);
                failed = false;
            } catch (e) {
                assert.match(e.message, /failed decode/);
            }
        });
        assert.strictEqual(wasm.rejected_handles(), before);
        if (!failed) continue;
    }
};
