const wasm = require('wasm-bindgen-test.js');
const assert = require('assert');

const noDebug = process.env.WASM_BINDGEN_NO_DEBUG != null;
// Which boundaries the glue validates: `all` under `--debug` and `none`
// otherwise, unless `WASM_BINDGEN_VALIDATE` picks a mode.
const mode = process.env.WASM_BINDGEN_VALIDATE ?? (noDebug ? 'none' : 'all');

exports.js_validation_mode = () => mode;
exports.js_call_closure = (cb, arg) => cb(arg);
exports.js_try_call_closure = (cb, arg) => cb(arg);
exports.js_call_inline_untrusted = (cb, arg) => cb(arg);
exports.js_try_call_inline_untrusted = (cb, arg) => cb(arg);
exports.js_call_inline_trusted = (cb, arg) => cb(arg);
exports.js_untrusted_bad_u32 = () => '42';
exports.js_untrusted_bad_f64 = () => '3.5';
exports.js_untrusted_bad_i64 = () => '99';
exports.js_trusted_bad_u32 = () => '42';
exports.js_untrusted_async_bad_u32 = async () => '42';
exports.js_trusted_async_bad_u32 = async () => '42';

function assertTypeError(fn) {
    assert.throws(fn, err => err instanceof TypeError);
}

exports.js_test_validation = () => {
    const I64_MIN = BigInt('-9223372036854775808');
    const I64_MAX = BigInt('9223372036854775807');
    const U64_MAX = BigInt('18446744073709551615');

    // A number converts as Wasm's `ToInt32` does, validated or not: the
    // fraction is dropped, `NaN` and infinities are 0, and the rest wraps.
    assert.strictEqual(wasm.val_i8(1.9), 1);
    assert.strictEqual(wasm.val_i8(-1.9), -1);
    assert.strictEqual(wasm.val_i8(NaN), 0);
    assert.strictEqual(wasm.val_i8(Infinity), 0);
    assert.strictEqual(wasm.val_i8(300), 44);
    assert.strictEqual(wasm.val_i8(-300), -44);
    assert.strictEqual(wasm.val_u8(-1), 255);
    assert.strictEqual(wasm.val_u8(300), 44);
    assert.strictEqual(wasm.val_i16(40000), -25536);
    assert.strictEqual(wasm.val_u16(70000), 4464);
    assert.strictEqual(wasm.val_u16(-1), 65535);
    assert.strictEqual(wasm.val_i32(2 ** 31), -2147483648);
    assert.strictEqual(wasm.val_i32(2 ** 32), 0);
    assert.strictEqual(wasm.val_i32(-Infinity), 0);
    assert.strictEqual(wasm.val_u32(-1), 4294967295);
    assert.strictEqual(wasm.val_u32(2 ** 32), 0);
    assert.strictEqual(wasm.val_u32(1.5), 1);

    assert.strictEqual(wasm.val_opt_i8(undefined), undefined);
    assert.strictEqual(wasm.val_opt_i8(300), 44);
    assert.strictEqual(wasm.val_opt_u8(-1), 255);
    assert.strictEqual(wasm.val_opt_i32(2 ** 32), 0);
    assert.strictEqual(wasm.val_opt_i32(-1.9), -1);
    assert.strictEqual(wasm.val_opt_i32(NaN), 0);
    assert.strictEqual(wasm.val_opt_u32(-1), 4294967295);
    assert.strictEqual(wasm.val_opt_f64(undefined), undefined);
    assert.strictEqual(wasm.val_opt_f64(1.5), 1.5);

    // A bigint wraps as `ToBigInt64` does, and a number is never one.
    assert.strictEqual(wasm.val_i64(I64_MIN), I64_MIN);
    assert.strictEqual(wasm.val_i64(I64_MAX + BigInt(1)), I64_MIN);
    assert.strictEqual(wasm.val_u64(U64_MAX), U64_MAX);
    assert.strictEqual(wasm.val_u64(BigInt(-1)), U64_MAX);
    assert.strictEqual(wasm.val_u64(BigInt(1) << BigInt(64)), BigInt(0));
    assert.strictEqual(wasm.val_opt_i64(undefined), undefined);
    assert.strictEqual(wasm.val_opt_i64(null), undefined);
    assert.strictEqual(wasm.val_opt_u64(BigInt(-1)), U64_MAX);
    for (const fn of [wasm.val_i64, wasm.val_u64, wasm.val_opt_i64, wasm.val_opt_u64]) {
        assertTypeError(() => fn(5));
    }

    if (mode === 'none') {
        // Nothing is validated, so every value converts as Wasm converts it.
        assert.strictEqual(wasm.val_u32('42'), 42);
        assert.strictEqual(wasm.val_u32(undefined), 0);
        assert.strictEqual(wasm.val_u32(true), 1);
        assert.strictEqual(wasm.val_f64('3.5'), 3.5);
        assert.ok(Number.isNaN(wasm.val_f64(undefined)));
        assert.strictEqual(wasm.val_i64('99'), BigInt(99));
        assert.strictEqual(wasm.val_bool(1), true);
        assert.strictEqual(wasm.val_bool(0), false);
    } else {
        // An export is untrusted, so the type of its arguments is checked.
        for (const fn of [
            wasm.val_i8,
            wasm.val_u8,
            wasm.val_i16,
            wasm.val_u16,
            wasm.val_i32,
            wasm.val_u32,
            wasm.val_f32,
            wasm.val_f64,
            wasm.val_safe_i64,
            wasm.val_safe_u64,
        ]) {
            for (const bad of ['5', undefined, null, {}, true, BigInt(1)]) {
                assertTypeError(() => fn(bad));
            }
        }
        for (const fn of [wasm.val_opt_i8, wasm.val_opt_u8, wasm.val_opt_i32, wasm.val_opt_u32, wasm.val_opt_f64]) {
            assertTypeError(() => fn('1'));
        }
        for (const fn of [wasm.val_i64, wasm.val_u64, wasm.val_opt_i64, wasm.val_opt_u64]) {
            for (const bad of ['5', {}, true]) {
                assertTypeError(() => fn(bad));
            }
        }
        for (const fn of [wasm.val_i64, wasm.val_u64]) {
            assertTypeError(() => fn(undefined));
            assertTypeError(() => fn(null));
        }
        for (const bad of [0, 1, 'true', null, undefined]) {
            assertTypeError(() => wasm.val_bool(bad));
        }
        for (const bad of [123, true, {}, null, undefined]) {
            assertTypeError(() => wasm.val_string(bad));
        }
    }

    // A trusted export is only validated under `all`.
    if (mode === 'all') {
        assertTypeError(() => wasm.val_trusted_u32('42'));
        assertTypeError(() => wasm.val_trusted_i64('5'));
    } else {
        assert.strictEqual(wasm.val_trusted_u32('42'), 42);
        assert.strictEqual(wasm.val_trusted_i64('5'), BigInt(5));
    }
};
