const wasm = require('wasm-bindgen-test.js');
const assert = require('assert');

// `:fresh` means the value owns its entire backing buffer (a copy), `:view`
// means it aliases a larger buffer (wasm linear memory).
const describe = (v) => `${v.constructor.name}:${v.buffer.byteLength === v.byteLength ? 'fresh' : 'view'}`;

exports.js_in_place = () => {
    const r = new wasm.BorrowedReturns();

    const bytes = r.bytes();
    assert.strictEqual(describe(bytes), 'Uint8Array:fresh');
    assert.deepStrictEqual(Array.from(bytes), [1, 2, 3]);

    const floats = r.floats();
    assert.strictEqual(describe(floats), 'Float64Array:fresh');
    assert.deepStrictEqual(Array.from(floats), [1.5, 2.5]);

    const bigints = r.bigints();
    assert.strictEqual(describe(bigints), 'BigInt64Array:fresh');
    assert.deepStrictEqual(Array.from(bigints), [-1n, 0n, 1n]);

    assert.strictEqual(r.text(), 'hello');
    assert.strictEqual(r.text_mut(), 'hello!');
    assert.strictEqual(r.text(), 'hello!');

    const getter = r.bytes_getter;
    assert.strictEqual(describe(getter), 'Uint8Array:fresh');
    assert.deepStrictEqual(Array.from(getter), [1, 2, 3]);

    assert.deepStrictEqual(Array.from(r.bytes_from_macro()), [1, 2, 3]);
    assert.deepStrictEqual(Array.from(r.bytes_paren()), [1, 2, 3]);

    r.free();
};

exports.js_fresh_after_mutation = () => {
    const r = new wasm.BorrowedReturns();
    const bytes = r.bytes();
    const floats = r.floats();
    const text = r.text();
    r.overwrite(9);
    assert.deepStrictEqual(Array.from(bytes), [1, 2, 3]);
    assert.deepStrictEqual(Array.from(floats), [1.5, 2.5]);
    assert.strictEqual(text, 'hello');
    assert.deepStrictEqual(Array.from(r.bytes()), [9, 9, 9]);
    r.free();
};

exports.js_fresh_after_free = () => {
    const r = new wasm.BorrowedReturns();
    const bytes = r.bytes();
    const text = r.text();
    r.reallocate();
    r.free();
    // Reuse the freed allocations.
    const other = new wasm.BorrowedReturns();
    other.overwrite(7);
    assert.deepStrictEqual(Array.from(bytes), [1, 2, 3]);
    assert.strictEqual(text, 'hello');
    other.free();
};

exports.js_empty = () => {
    const r = wasm.BorrowedReturns.empty();
    assert.strictEqual(describe(r.bytes()), 'Uint8Array:fresh');
    assert.strictEqual(r.bytes().length, 0);
    assert.strictEqual(r.floats().length, 0);
    assert.strictEqual(r.text(), '');
    assert.deepStrictEqual(r.values(), []);
    assert.deepStrictEqual(r.strs(), []);
    assert.deepStrictEqual(r.strings(), []);
    assert.deepStrictEqual(r.flags(), []);
    r.free();
};

exports.js_handles = () => {
    const r = new wasm.BorrowedReturns();
    const first = r.values();
    const second = r.values();
    assert.ok(Array.isArray(first));
    assert.notStrictEqual(first, second);
    assert.strictEqual(first.length, 2);
    // The handles stay owned by Rust: each call reads the same objects.
    assert.strictEqual(first[0], second[0]);
    assert.strictEqual(typeof first[0], 'object');
    assert.strictEqual(first[1], 'x');
    assert.strictEqual(r.values()[1], 'x');
    r.free();
};

exports.js_encoded = () => {
    const r = new wasm.BorrowedReturns();
    assert.deepStrictEqual(r.strs(), ['a', 'bc']);
    assert.deepStrictEqual(r.strings(), ['de', 'f']);
    assert.deepStrictEqual(r.flags(), [true, false, true]);
    assert.deepStrictEqual(r.chars(), ['a', '🦀']);
    assert.deepStrictEqual(r.colors(), [wasm.BorrowedColor.Red, wasm.BorrowedColor.Blue]);
    // Again, to check the buffers were freed and the elements are intact.
    assert.deepStrictEqual(r.strs(), ['a', 'bc']);
    assert.deepStrictEqual(r.strings(), ['de', 'f']);
    r.free();
};

exports.js_freed_during_call = () => {
    const ownershipErr = /attempted to take ownership of Rust value while it was borrowed/;

    // Freeing `self` inside a JS callback during `&self` or `&mut self` must throw
    // rather than return a pointer into freed memory.
    {
        const r = new wasm.BorrowedReturns();
        assert.throws(
            () => r.bytes_after_callback(() => { try { r.free(); } catch {} }),
            ownershipErr,
        );
    }
    {
        const r = new wasm.BorrowedReturns();
        assert.throws(
            () => r.bytes_mut_after_callback(() => { try { r.free(); } catch {} }),
            ownershipErr,
        );
    }

    // Freeing `self` from a crafted `&mut [u8]` argument's `buffer` getter during
    // `MutSlice::drop` must also throw rather than read freed memory.
    {
        const r = new wasm.BorrowedReturns();
        const crafted = new Uint8Array(4);
        const backing = crafted.buffer;
        Object.defineProperty(crafted, 'buffer', {
            get() {
                try { r.free(); } catch {}
                return backing;
            },
        });
        assert.throws(() => r.bytes_with_mut_slice(crafted), ownershipErr);
    }

    // Passing `self` again as another `&BorrowedReturns` argument must not fool
    // the refcount check: the extra argument borrow drops before the check.
    {
        const r = new wasm.BorrowedReturns();
        assert.throws(
            () => r.bytes_aliased(r, () => { try { r.free(); } catch {} }),
            ownershipErr,
        );
    }

    // When an enclosing call still holds `self`, an inner borrowed return still
    // succeeds because `self` stays alive until the outer call ends.
    {
        const r = new wasm.BorrowedReturns();
        let inner;
        r.call_while_borrowed(() => {
            inner = r.bytes_after_callback(() => { try { r.free(); } catch {} });
        });
        assert.deepStrictEqual(Array.from(inner), [1, 2, 3]);
    }
};

exports.js_static_wrappers = () => {
    const closure = wasm.borrowed_returns_closure();
    for (const v of [
        wasm.borrowed_returns_option(),
        wasm.borrowed_returns_nullable(),
        wasm.borrowed_returns_result(),
        closure(),
    ]) {
        assert.strictEqual(describe(v), 'Uint8Array:view');
        assert.deepStrictEqual(Array.from(v), [4, 5, 6]);
    }
};

exports.js_mut_view = () => {
    const v = wasm.borrowed_returns_mut_result();
    assert.strictEqual(describe(v), 'Uint8Array:view');
    v[0] = 1;
    v[2] = 3;
    assert.deepStrictEqual(Array.from(wasm.borrowed_returns_leaked()), [1, 0, 3]);
};
