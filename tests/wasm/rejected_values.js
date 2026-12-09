const wasm = require('wasm-bindgen-test.js');
const assert = require('assert');

const live = () => wasm.Kept.liveCount();

exports.rejectedArguments = () => {
    const before = live();
    const a = new wasm.Kept(1);
    const kept = () => {
        assert.strictEqual(a.value, 1);
        assert.strictEqual(live(), before + 1);
    };

    // An argument that is rejected leaves the ones before it with JS.
    assert.throws(() => wasm.rejected_point_then_point(a, {}), /expected instance of Kept/);
    kept();
    assert.throws(() => wasm.rejected_point_then_maybe_point(a, 1), /expected instance of Kept/);
    kept();
    assert.throws(() => wasm.rejected_point_then_char(a, '\uD800'));
    kept();
    if (process.env.WASM_BINDGEN_NO_DEBUG == null) {
        assert.throws(() => wasm.rejected_point_then_string(a, 123), /expected a string argument/);
        kept();
    }

    a.free();
    assert.strictEqual(live(), before);
};

// A function that returns through the stack takes its space there, which a
// rejected value mustn't leave taken or give back untaken.
exports.rejectedKeepsTheStack = () => {
    const before = live();
    const a = new wasm.Kept(1);
    const b = new wasm.Kept(2);
    const freed = new wasm.Kept(3);
    freed.free();
    const stack = wasm.rejected_stack();
    for (let i = 0; i < 8; i++) {
        assert.throws(() => a.merge({}));
        assert.throws(() => a.mergeMaybe(1));
        assert.throws(() => a.label({}));
        assert.throws(() => wasm.Kept.prototype.merge.call({}, b));
        // Only a debug build's glue knows the receiver was freed. Rust
        // otherwise throws from its own frames, which keep their stack.
        if (process.env.WASM_BINDGEN_NO_DEBUG == null) {
            assert.throws(() => freed.label(a));
            assert.throws(() => freed.merge(b));
        }
    }
    assert.strictEqual(wasm.rejected_stack(), stack);
    assert.strictEqual(a.value, 1);
    assert.strictEqual(b.value, 2);
    a.free();
    b.free();
    assert.strictEqual(live(), before);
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
};
